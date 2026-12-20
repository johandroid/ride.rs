//! Shared forecast at public places, never user waypoints.
use domain::{
    Reason, Risk,
    forecast::{Forecast, assess},
};
// OSM place nodes from the packaged Vallès dataset.
pub const PLACES: [(&str, f64, f64); 8] = [
    ("Terrassa", 41.5629623, 2.0100492),
    ("Sant Quirze del Vallès", 41.5331789, 2.0806453),
    ("Barberà del Vallès", 41.5172534, 2.1265942),
    ("Ripollet", 41.4993372, 2.1573095),
    ("Montcada i Reixac", 41.4800754, 2.187009),
    ("Santa Coloma de Gramenet", 41.4519395, 2.2080809),
    ("Sant Adrià de Besòs", 41.4304832, 2.2182775),
    ("Barcelona", 41.3825802, 2.177073),
];
use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;
use std::{sync::Arc, time::Duration};
use tokio::sync::RwLock;
#[derive(Clone, Debug)]
pub struct Hour {
    pub end: i64,
    pub mm: f64,
    pub gust: f64,
    pub temp: f64,
    pub chance: Option<u8>,
    pub code: Option<u8>,
}
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub fetched: i64,
    pub sites: Vec<Site>,
}
#[derive(Clone, Debug)]
pub struct Site {
    pub hours: Vec<Hour>,
    pub grid: [f64; 2],
}
pub type Shared = Arc<RwLock<Option<Snapshot>>>;
const TTL: i64 = 3 * 3600;
fn parse(value: &Value, fetched: i64) -> Option<Snapshot> {
    let sites = if let Some(batch) = value.as_array() {
        if batch.len() != PLACES.len() {
            return None;
        }
        batch
            .iter()
            .zip(PLACES)
            .map(|(v, (_, lat, lon))| {
                let s = parse_site(v, fetched)?;
                (domain::geo::km(s.grid, [lon, lat]) < 10.).then_some(s)
            })
            .collect::<Option<Vec<_>>>()?
    } else {
        vec![parse_site(value, fetched)?]
    };
    Some(Snapshot { fetched, sites })
}
fn parse_site(value: &Value, fetched: i64) -> Option<Site> {
    let grid = [value["longitude"].as_f64()?, value["latitude"].as_f64()?];
    if !domain::geo::valid(grid) {
        return None;
    }
    let h = &value["hourly"];
    let units = &value["hourly_units"];
    if units["precipitation"] != "mm"
        || units["wind_gusts_10m"] != "km/h"
        || units["temperature_2m"] != "°C"
    {
        return None;
    }
    let mut hours = vec![];
    for (i, t) in h["time"].as_array()?.iter().take(216).enumerate() {
        let end = t.as_i64()?;
        if end <= fetched || end > fetched + 8 * 86400 {
            continue;
        }
        let (Some(mm), Some(gust), Some(temp)) = (
            h["precipitation"][i].as_f64(),
            h["wind_gusts_10m"][i].as_f64(),
            h["temperature_2m"][i].as_f64(),
        ) else {
            continue;
        };
        if !(0.0..=1000.).contains(&mm)
            || !(0.0..=500.).contains(&gust)
            || !(-100.0..=65.).contains(&temp)
        {
            return None;
        }
        let chance = (units["precipitation_probability"] == "%")
            .then(|| h["precipitation_probability"][i].as_u64())
            .flatten()
            .filter(|v| *v <= 100)
            .map(|v| v as u8);
        let code=(units["weather_code"]=="wmo code").then(||h["weather_code"][i].as_u64()).flatten().filter(|v|matches!(v,0..=3|45|48|51|53|55|56|57|61|63|65|66|67|71|73|75|77|80..=82|85|86|95|96|99)).map(|v|v as u8);
        hours.push(Hour {
            chance,
            code,
            end,
            mm,
            gust,
            temp,
        });
    }
    (!hours.is_empty()).then_some(Site { hours, grid })
}
fn store(
    path: &str,
    site: &str,
    now: i64,
    new: Option<&Value>,
) -> rusqlite::Result<Option<Snapshot>> {
    let mut db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(2))?;
    db.execute_batch(
        "PRAGMA journal_mode=WAL; PRAGMA max_page_count=2048; PRAGMA journal_size_limit=524288;",
    )?;
    let tx = db.transaction()?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS forecast(site TEXT PRIMARY KEY, fetched INTEGER NOT NULL, payload TEXT NOT NULL); PRAGMA user_version=1;")?;
    tx.execute(
        "DELETE FROM forecast WHERE site<>?1 OR fetched<=?2 OR fetched>?3",
        params![site, now - TTL, now],
    )?;
    if let Some(v) = new {
        tx.execute(
            "INSERT OR REPLACE INTO forecast VALUES(?1,?2,?3)",
            params![site, now, v.to_string()],
        )?;
    }
    let row = tx
        .query_row(
            "SELECT fetched,payload FROM forecast WHERE site=?1",
            [site],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
        )
        .optional()?;
    tx.commit()?;
    Ok(row.and_then(|(ts, s)| parse(&serde_json::from_str(&s).ok()?, ts)))
}
fn delay(errors: u32, active: bool) -> u64 {
    if errors > 0 {
        (900u64 << errors.min(3)).min(7200)
    } else if active {
        1800
    } else {
        3600
    }
}
pub fn start(demo: bool) -> Shared {
    let state = Shared::default();
    let output = state.clone();
    if demo {
        return state;
    }
    let (site, y, x) = if std::env::var("OPEN_METEO_CORRIDOR").as_deref() == Ok("personal") {
        let lat = PLACES.map(|p| p.1.to_string()).join(",");
        let lon = PLACES.map(|p| p.2.to_string()).join(",");
        ("valles-v2".to_string(), lat, lon)
    } else {
        let Ok(site) = std::env::var("OPEN_METEO_PERSONAL_LAT_LON") else {
            return state;
        };
        let Some((lat, lon)) = site.split_once(',') else {
            return state;
        };
        let (Ok(x), Ok(y)) = (lon.parse::<f64>(), lat.parse::<f64>()) else {
            return state;
        };
        if !domain::geo::valid([x, y]) {
            return state;
        }
        (site, y.to_string(), x.to_string())
    };
    tokio::spawn(async move {
        let path = std::env::var("CACHE_PATH").unwrap_or("tiempo.sqlite".into());
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("HTTP");
        let mut errors = 0u32;
        let mut initial = true;
        loop {
            let now = Timestamp::now().as_second();
            let mut payload = None;
            if !initial {
                let url = format!(
                    "https://api.open-meteo.com/v1/forecast?latitude={y}&longitude={x}&hourly=temperature_2m,precipitation,wind_gusts_10m,precipitation_probability,weather_code&timeformat=unixtime&forecast_days=9"
                );
                payload = crate::routing::fetch(client.get(url), 384000)
                    .await
                    .filter(|v| parse(v, now).is_some());
                errors = if payload.is_some() {
                    0
                } else {
                    errors.saturating_add(1)
                };
            }
            let file = path.clone();
            let key = site.clone();
            let fresh = payload.as_ref().and_then(|v| parse(v, now));
            let snapshot = match tokio::task::spawn_blocking(move || {
                store(&file, &key, now, payload.as_ref())
            })
            .await
            {
                Ok(Ok(s)) => s,
                _ => {
                    eprintln!("event=cache_unavailable");
                    fresh
                }
            };
            let active = snapshot.as_ref().is_some_and(|s| {
                s.sites.iter().any(|site| {
                    site.hours
                        .iter()
                        .filter(|h| h.end > now)
                        .take(4)
                        .any(|h| h.mm > 0. || h.gust > 35.)
                })
            });
            let wait = if initial {
                snapshot.as_ref().map_or(0, |s| {
                    (s.fetched + delay(0, active) as i64 - now).max(0) as u64
                })
            } else {
                delay(errors, active) + now.unsigned_abs() % 45
            };
            *output.write().await = snapshot;
            initial = false;
            tokio::time::sleep(Duration::from_secs(wait)).await;
        }
    });
    state
}
#[test]
fn synthetic_restart_and_expiry() {
    let path = std::env::temp_dir().join(format!("tiempo-test-{}.sqlite", std::process::id()));
    let file = path.to_str().unwrap();
    let mut v = serde_json::json!({"latitude":41,"longitude":2,"hourly_units":{"precipitation":"mm","temperature_2m":"°C","wind_gusts_10m":"km/h"},"hourly":{"time":[3600],"precipitation":[0],"temperature_2m":[12],"wind_gusts_10m":[30]}});
    assert!(store(file, "synthetic", 1, Some(&v)).unwrap().is_some());
    assert!(store(file, "synthetic", 2, None).unwrap().is_some());
    assert!(store(file, "synthetic", 1 + TTL, None).unwrap().is_none());
    v["hourly"]["precipitation"][0] = Value::Null;
    assert!(parse(&v, 1).is_none());
    assert!(delay(0, true) < delay(0, false) && delay(4, true) > delay(1, true));
    std::fs::remove_file(path).unwrap();
}

pub struct Window {
    pub values: Vec<Forecast>,
    pub bike: Risk,
    pub car: Risk,
    pub reason: Reason,
    pub worst: usize,
    pub rain: f64,
    pub gust: f64,
    pub chance: u8,
    pub low: f64,
    pub high: f64,
}
impl Snapshot {
    pub fn grids(&self) -> usize {
        self.sites
            .iter()
            .map(|s| s.grid.map(f64::to_bits))
            .collect::<std::collections::HashSet<_>>()
            .len()
    }
    pub fn window(&self, now: i64, start: i64) -> Option<Window> {
        if self.sites.len() != PLACES.len()
            || !(0..4500).contains(&(now - self.fetched))
            || start % 3600 != 0
        {
            return None;
        }
        let mut values = Vec::new();
        for site in &self.sites {
            for end in [start + 3600, start + 7200] {
                let h = site.hours.iter().find(|h| h.end == end)?;
                values.push(Forecast {
                    mm: h.mm,
                    chance: h.chance?,
                    gust: h.gust,
                    temp: h.temp,
                    code: h.code?,
                });
            }
        }
        let (bike, reason, worst) = assess(&values, false);
        let car = assess(&values, true).0;
        Some(Window {
            bike,
            car,
            reason,
            worst: worst / 2,
            rain: values.iter().map(|h| h.mm).fold(0., f64::max),
            gust: values.iter().map(|h| h.gust).fold(0., f64::max),
            chance: values.iter().map(|h| h.chance).max()?,
            low: values.iter().map(|h| h.temp).fold(f64::INFINITY, f64::min),
            high: values
                .iter()
                .map(|h| h.temp)
                .fold(f64::NEG_INFINITY, f64::max),
            values,
        })
    }
}
#[test]
fn synthetic_incomplete_window() {
    let h = Hour {
        end: 3600,
        mm: 0.,
        gust: 10.,
        temp: 12.,
        chance: Some(10),
        code: Some(1),
    };
    let site = Site {
        grid: [2., 41.],
        hours: vec![h.clone(), Hour { end: 7200, ..h }],
    };
    let mut s = Snapshot {
        fetched: 1,
        sites: vec![site; 8],
    };
    assert_eq!(s.grids(), 1);
    assert_eq!(s.window(1, 0).unwrap().bike, Risk::Go);
    assert!(s.window(4501, 0).is_none());
    s.sites[3].hours[1].mm = 2.;
    assert_eq!(s.window(1, 0).unwrap().worst, 3);
    s.sites[5].hours[0].chance = None;
    assert!(s.window(1, 0).is_none());
}
