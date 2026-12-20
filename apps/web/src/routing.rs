use domain::geo::{Point, distinct, km, sample, valid};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::sync::Semaphore;

pub struct Router {
    client: reqwest::Client,
    slots: Semaphore,
    photon: String,
    valhalla: String,
}
#[derive(Deserialize)]
struct Geometry {
    coordinates: Vec<Point>,
}
#[derive(Deserialize)]
pub struct Route {
    geometry: Geometry,
    pub distance: f64,
    pub duration: f64,
}
impl Route {
    pub fn line(&self) -> &[Point] {
        &self.geometry.coordinates
    }
}
impl Router {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(6))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("HTTP"),
            slots: Semaphore::new(3),
            photon: std::env::var("PHOTON").unwrap_or_default(),
            valhalla: std::env::var("VALHALLA").unwrap_or_default(),
        }
    }
    async fn locate(&self, text: &str) -> Option<Point> {
        let text = text.trim();
        if text.is_empty() || text.len() > 160 {
            return None;
        }
        if let Some((lat, lon)) = text.split_once(',')
            && let (Ok(y), Ok(x)) = (lat.trim().parse(), lon.trim().parse())
        {
            return valid([x, y]).then_some([x, y]);
        }
        let data = fetch(
            self.client
                .get(format!("{}/api", self.photon))
                .query(&[("q", text), ("limit", "1")]),
            64000,
        )
        .await?;
        let p = serde_json::from_value(data.pointer("/features/0/geometry/coordinates")?.clone())
            .ok()?;
        valid(p).then_some(p)
    }
    pub async fn plan(&self, from: &str, to: &str, car: bool, tolls: bool) -> Vec<Route> {
        let Ok(_permit) = self.slots.try_acquire() else {
            return vec![];
        };
        let (Some(a), Some(b)) = tokio::join!(self.locate(from), self.locate(to)) else {
            return vec![];
        };
        if !(0.01..=600.).contains(&km(a, b)) {
            return vec![];
        }
        let mode = if car { "auto" } else { "motorcycle" };
        let mut body = json!({"locations":([a,b].map(|[lon,lat]|json!({"lon":lon,"lat":lat}))),"costing":mode,"alternates":2,"format":"osrm","shape_format":"geojson","units":"kilometers"});
        if tolls {
            body["costing_options"][mode] = json!({"use_tolls":0.0,"exclude_tolls":true});
        }
        let Some(data) = fetch(
            self.client
                .post(format!("{}/route", self.valhalla))
                .json(&body),
            2000000,
        )
        .await
        else {
            return vec![];
        };
        parse(data, a, b)
    }
}
pub async fn fetch(request: reqwest::RequestBuilder, max: usize) -> Option<Value> {
    let mut res = request.send().await.ok()?.error_for_status().ok()?;
    let mut bytes = Vec::new();
    while let Some(chunk) = res.chunk().await.ok()? {
        if bytes.len() + chunk.len() > max {
            return None;
        }
        bytes.extend_from_slice(&chunk)
    }
    serde_json::from_slice(&bytes).ok()
}
fn parse(data: Value, a: Point, b: Point) -> Vec<Route> {
    let mut accepted: Vec<Vec<Point>> = Vec::new();
    let Some(routes) = data["routes"].as_array() else {
        return vec![];
    };
    routes
        .iter()
        .take(3)
        .filter_map(|v| {
            let r: Route = serde_json::from_value(v.clone()).ok()?;
            if !(1.0..=800000.).contains(&r.distance) || !(1.0..=86400.).contains(&r.duration) {
                return None;
            }
            let points = sample(r.line())?;
            if km(points[0], a) > 1.
                || km(*points.last()?, b) > 1.
                || accepted.iter().any(|other| !distinct(&points, other))
            {
                return None;
            }
            accepted.push(points);
            Some(r)
        })
        .collect()
}
#[test]
fn synthetic_duplicates() {
    let a = [1., 41.];
    let b = [1.3, 41.];
    let r = json!({"geometry":{"coordinates":[a,b]},"distance":26000,"duration":1800});
    assert_eq!(parse(json!({"routes":[r,r]}), a, b).len(), 1);
    assert!(parse(json!({"routes":[r]}), b, a).is_empty());
}
