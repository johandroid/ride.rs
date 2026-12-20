use domain::geo::{Point, sample, valid};
use jiff::Timestamp;
use serde::Deserialize;
use std::{sync::Arc, time::Duration};
use tokio::sync::RwLock;

#[derive(Deserialize)]
pub struct Trip {
    pub km: f64,
    pub line: Vec<Point>,
    pub points: Vec<(Point, String)>,
}
#[derive(Clone, Debug)]
pub struct Marker {
    pub point: Point,
    pub title: String,
    pub direction: Direction,
    pub kind: &'static str,
    pub detail: String,
    pub url: Option<String>,
}
#[derive(Default, Clone)]
pub struct Feed {
    pub updated: Option<i64>,
    pub entries: Vec<Marker>,
    pub raw: Option<Arc<str>>,
    pub failed: bool,
}
impl Feed {
    pub fn fresh(&self, seconds: i64) -> bool {
        self.updated
            .is_some_and(|t| (0..seconds).contains(&(Timestamp::now().as_second() - t)))
    }
}
#[derive(Default)]
pub struct Corridor {
    pub trip: Option<Arc<Trip>>,
    pub events: Arc<RwLock<Feed>>,
    pub cameras: Arc<RwLock<Feed>>,
}
impl Corridor {
    pub fn start(demo: bool) -> Self {
        let mut state = Self::default();
        let path = if std::env::var("PRIVATE_INSTANCE").as_deref() == Ok("1") {
            std::env::var("LOCAL_TRIP").unwrap_or_default()
        } else {
            String::new()
        };
        if demo {
            return state;
        }
        let trip = (!path.is_empty()).then(|| {
            let trip: Trip = serde_json::from_slice(&std::fs::read(path).expect("LOCAL_TRIP file"))
                .expect("LOCAL_TRIP schema");
            assert!(sample(&trip.line).is_some() && trip.points.iter().all(|(p, _)| valid(*p)));
            Arc::new(trip)
        });
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("HTTP");
        for (camera, feed) in [(true, state.cameras.clone()), (false, state.events.clone())] {
            let client = client.clone();
            let trip = trip.clone();
            tokio::spawn(async move {
                let mut errors = 0u32;
                loop {
                    let delay = if let Some(raw) = load(&client, camera).await {
                        let entries = trip
                            .as_ref()
                            .and_then(|t| parse(&raw, camera, &t.line))
                            .unwrap_or_default();
                        *feed.write().await = Feed {
                            updated: Some(Timestamp::now().as_second()),
                            entries,
                            raw: Some(raw),
                            failed: false,
                        };
                        errors = 0;
                        if camera { 21600 } else { 300 }
                    } else {
                        feed.write().await.failed = true;
                        errors = (errors + 1).min(5);
                        150 << errors
                    };
                    tokio::time::sleep(Duration::from_secs(delay)).await
                }
            });
        }
        state.trip = trip;
        state
    }
}
async fn load(client: &reqwest::Client, camera: bool) -> Option<Arc<str>> {
    let file = if camera {
        "cameres.xml"
    } else {
        "incidenciesGML.xml"
    };
    let mut res = client
        .get(format!("https://www.gencat.cat/transit/opendata/{file}"))
        .send()
        .await
        .ok()?;
    if !res.status().is_success() {
        return None;
    }
    let mut bytes = Vec::new();
    while let Some(b) = res.chunk().await.ok()? {
        if bytes.len() + b.len() > 2_000_000 {
            return None;
        }
        bytes.extend_from_slice(&b)
    }
    let xml = std::str::from_utf8(&bytes).ok()?;
    roxmltree::Document::parse(xml)
        .ok()?
        .root_element()
        .has_tag_name("FeatureCollection")
        .then(|| Arc::from(xml))
}
// Approximate local projection for this corridor. Proximity never establishes direction.
fn near(p: Point, line: &[Point]) -> bool {
    let offset = |q: Point| [(q[0] - p[0]) * 83400., (q[1] - p[1]) * 111200.];
    line.windows(2).any(|s| {
        let [x, y] = offset(s[0]);
        let [u, v] = offset(s[1]);
        let (dx, dy) = (u - x, v - y);
        let t = (-(x * dx + y * dy) / (dx * dx + dy * dy).max(0.001)).clamp(0., 1.);
        (x + t * dx).hypot(y + t * dy) < 200.
    })
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Direction {
    Along,
    Both,
    Unclear,
    Against,
}

// Two OSM highway=milestone nodes per road in increasing PK order.
// C-58 km 2 and 9, B-10 km 1 and 7 (Geofabrik 2026-12-15).
fn increasing(line: &[Point], road: &str) -> Option<bool> {
    let [low, high] = match road {
        "C-58" => [[2.171901, 41.4673464], [2.11896, 41.5044357]],
        "B-10" => [[2.2050536, 41.4446899], [2.2097026, 41.3996456]],
        _ => return None,
    };
    let index = |p| line.iter().position(|q| domain::geo::km(*q, p) < 0.15);
    let (a, b) = (index(low)?, index(high)?);
    (a != b).then_some(a < b)
}

fn classify(route: Option<bool>, direction: &str, from: &str, to: &str) -> Direction {
    use Direction::*;
    let increasing = match direction.to_lowercase().as_str() {
        "ambdos sentits" | "ambdós sentits" | "ambdós" | "ambdos" => return Both,
        "creixent" => true,
        "decreixent" => false,
        _ => return Unclear,
    };
    let Some(route) = route else { return Unclear };
    if let (Ok(a), Ok(b)) = (from.parse::<f64>(), to.parse::<f64>())
        && a != b
        && (b > a) != increasing
    {
        return Unclear;
    }
    if route == increasing { Along } else { Against }
}

fn kind(title: &str, cause: &str, description: &str) -> &'static str {
    let text = format!("{title} {cause} {description}").to_lowercase();
    if text.contains("calçada tallada") || text.contains("via tallada") {
        "closed"
    } else if text.contains("accident") {
        "accident"
    } else if text.contains("obres") || text.contains("treballs") {
        "works"
    } else if text.contains("retenci") || text.contains("circulació intensa") {
        "queue"
    } else {
        "alert"
    }
}

struct Fields<'a>(roxmltree::Node<'a, 'a>);
impl Fields<'_> {
    fn get(&self, key: &str) -> &str {
        self.0
            .descendants()
            .find(|n| n.has_tag_name(key))
            .and_then(|n| n.text())
            .unwrap_or("")
            .trim()
    }
    fn camera(&self, point: Point, road: &str) -> Option<Marker> {
        let get = |key: &str| self.get(key);
        let (_, file) = get("link").split_once("?sctidcam=")?;
        if file.len() > 32
            || !file
                .strip_suffix(".gif")
                .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        {
            return None;
        }
        Some(Marker {
            point,
            direction: Direction::Unclear,
            kind: "camera",
            title: format!("{road} · km {}", get("pk")),
            detail: get("municipi").to_owned(),
            url: Some(format!(
                "https://mct.gencat.cat/mct2bo/RenderService?sctidcam={file}"
            )),
        })
    }
    fn event(&self, point: Point, road: &str, route: Option<bool>) -> Option<Marker> {
        let get = |key: &str| self.get(key);
        if get("descripcio").is_empty() || get("data").is_empty() {
            return None;
        }
        let direction = classify(route, get("sentit"), get("pk_inici"), get("pk_fi"));
        Some(Marker {
            point,
            direction: check_terminal(road, get("cap_a"), route, direction),
            kind: kind(get("descripcio_tipus"), get("causa"), get("descripcio")),
            title: format!(
                "{road} · km {}–{} · {}",
                get("pk_inici"),
                get("pk_fi"),
                get("descripcio_tipus")
            ),
            detail: format!(
                "{} · {} · {} · {} · {}",
                get("causa"),
                get("descripcio"),
                get("sentit"),
                get("cap_a"),
                get("data")
            ),
            url: None,
        })
    }
}
// Destination text can flag a contradiction, never establish a direction on its own.
fn check_terminal(
    road: &str,
    destination: &str,
    route: Option<bool>,
    direction: Direction,
) -> Direction {
    let increasing = match (road, destination) {
        ("B-10", "NUS TRINITAT") | ("C-58", "BARCELONA") => false,
        ("B-10", "NUS LLOBREGAT") | ("C-58", "TERRASSA") => true,
        _ => return direction,
    };
    match (direction, route) {
        (Direction::Along, Some(r)) if r != increasing => Direction::Unclear,
        (Direction::Against, Some(r)) if r == increasing => Direction::Unclear,
        _ => direction,
    }
}

pub fn parse(xml: &str, camera: bool, line: &[Point]) -> Option<Vec<Marker>> {
    let doc = roxmltree::Document::parse(xml).ok()?;
    if !doc.root_element().has_tag_name("FeatureCollection") {
        return None;
    }
    let c58 = increasing(line, "C-58");
    let b10 = increasing(line, "B-10");
    let mut entries: Vec<Marker> = vec![];
    let mut min = [180_f64, 90_f64];
    let mut max = [-180_f64, -90_f64];
    for p in line {
        for j in 0..2 {
            min[j] = min[j].min(p[j] - 0.003);
            max[j] = max[j].max(p[j] + 0.003);
        }
    }
    for node in doc
        .descendants()
        .filter(|n| n.has_tag_name("featureMember"))
    {
        let fields = Fields(node);
        let road = fields.get("carretera");
        let route = match road {
            "C-58" => c58,
            "B-10" => b10,
            "" => continue,
            _ => None,
        };
        let (x, y) = fields.get("coordinates").split_once(',')?;
        let point = [x.parse().ok()?, y.parse().ok()?];
        if !valid(point) {
            return None;
        }
        if (0..2).any(|j| point[j] < min[j] || point[j] > max[j]) || !near(point, line) {
            continue;
        }
        let marker = if camera {
            let Some(marker) = fields.camera(point, road) else {
                continue;
            };
            marker
        } else {
            fields.event(point, road, route)?
        };
        if !entries
            .iter()
            .any(|e| e.point == point && e.title == marker.title && e.detail == marker.detail)
        {
            entries.push(marker)
        }
    }
    entries.sort_by(|a, b| {
        a.direction
            .cmp(&b.direction)
            .then_with(|| b.point[1].total_cmp(&a.point[1]))
    });
    Some(entries)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_camera() {
        let xml = r#"<FeatureCollection><featureMember><coordinates>2.1,41.5</coordinates><carretera>C-58</carretera><pk>1</pk><municipi>A</municipi><link>http://mct.gencat.cat/mct2bo/RenderService?sctidcam=nc1.gif</link></featureMember></FeatureCollection>"#;
        let route = [[2.09, 41.5], [2.11, 41.5]];
        assert_eq!(parse(xml, true, &route).unwrap().len(), 1);
        assert!(
            parse(xml, true, &[[1., 42.], [1.1, 42.]])
                .unwrap()
                .is_empty()
        );
        assert!(
            parse(&xml.replace("nc1.gif", "../../bad.gif"), true, &route)
                .unwrap()
                .is_empty()
        );
        assert!(parse("<html/>", false, &route).is_none());
    }

    #[test]
    fn synthetic_incident_preserves_direction() {
        let record = "<featureMember><coordinates>2.101,41.5001</coordinates><carretera>B-10</carretera><sentit>Creixent</sentit><descripcio>synthetic</descripcio><data>Wed, 16 Dec 2026 15:53:23 GMT</data></featureMember>";
        let xml = format!("<FeatureCollection>{record}{record}</FeatureCollection>");
        let line = [[2., 41.5], [2.2, 41.5]];
        let events = parse(&xml, false, &line).unwrap();
        assert_eq!(events.len(), 1);
        assert!(events[0].detail.contains("Creixent"));
        let nearby = parse(&xml.replace("B-10", "C-16"), false, &line).unwrap();
        assert_eq!(nearby[0].direction, Direction::Unclear);
        assert!(
            parse(&xml.replace("41.5001", "41.52"), false, &line)
                .unwrap()
                .is_empty()
        );
        assert!(parse(&xml.replace("41.5001", "NaN"), false, &line).is_none());
    }
}

#[test]
fn synthetic_directions() {
    use Direction::*;
    assert_eq!(classify(Some(false), "Decreixent", "11", "9"), Along);
    assert_eq!(classify(Some(true), "Decreixent", "11", "9"), Against);
    assert_eq!(classify(Some(true), "Creixent", "1", "7"), Along);
    assert_eq!(classify(Some(true), "Creixent", "7", "1"), Unclear);
    assert_eq!(classify(None, "Ambdós sentits", "5", "1"), Both);
    assert_eq!(classify(None, "Creixent", "1", "2"), Unclear);
    assert_eq!(classify(Some(true), "", "1", "2"), Unclear);
}

#[test]
fn synthetic_reverse_and_conflict() {
    let line = [[2.2050536, 41.4446899], [2.2097026, 41.3996456]];
    assert_eq!(increasing(&line, "B-10"), Some(true));
    assert_eq!(increasing(&[line[1], line[0]], "B-10"), Some(false));
    assert_eq!(
        check_terminal("B-10", "NUS TRINITAT", Some(true), Direction::Along),
        Direction::Unclear
    );
    assert_eq!(
        check_terminal("B-10", "NUS LLOBREGAT", Some(true), Direction::Along),
        Direction::Along
    );
    assert_eq!(kind("Retenció", "Accident", ""), "accident");
    assert_eq!(kind("Retenció", "Obres", ""), "works");
}
