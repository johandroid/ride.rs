//! Conservative comparison of departures. One hour of exposure, no ETA.
use crate::{
    departure,
    roads::Leg,
    weather::{Hour, PLACES, Site, Snapshot},
};
use domain::{
    Reason, Risk,
    forecast::{Forecast, assess},
    geo::{Point, km},
};
use jiff::{Timestamp, civil::Date};

pub const WINDOWS: [(u32, u32); 2] = [(450, 570), (960, 1200)];

pub fn clock(m: u32) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}
pub fn date_at(now: i64, delta: i32) -> Date {
    let mut d = Timestamp::from_second(now)
        .unwrap()
        .in_tz("Europe/Madrid")
        .unwrap()
        .date();
    for _ in 0..delta.unsigned_abs() {
        d = if delta < 0 {
            d.yesterday()
        } else {
            d.tomorrow()
        }
        .unwrap();
    }
    d
}
pub fn weekday(d: Date) -> usize {
    d.weekday().to_monday_zero_offset() as usize
}
pub fn parse_points(s: &str) -> Option<[Point; 2]> {
    fn point(text: &str) -> Option<Point> {
        let (y, x) = text.split_once(',')?;
        let p = [x.trim().parse().ok()?, y.trim().parse().ok()?];
        domain::geo::valid(p).then_some(p)
    }
    let (a, b) = s.split_once('|')?;
    Some([point(a)?, point(b)?])
}
pub fn scenario(now: i64) -> Snapshot {
    let sites = PLACES
        .iter()
        .enumerate()
        .map(|(i, &(_, lat, lon))| {
            let hours = (0..216)
                .map(|k| {
                    let h = (k + 6) % 24;
                    let d = (k + 6) / 24;
                    let (mm, gust, code) = match (d, h, i) {
                        (0, 6..=7, 0..=2) => (0., 44., 2),
                        (0, 16, 3..=4) => (1.8, 29., 61),
                        (0, 17, 3..=5) => (5.2, 49., 95),
                        (2, 7..=10, _) => (0.4, 22., 66),
                        (3, 12..=13, _) | (5, 8..=19, _) => (1., 18., 61),
                        (4, 16..=20, _) => (0., 58., 3),
                        _ => (0., 15., if h % 3 == 0 { 0 } else { 1 }),
                    };
                    Hour {
                        end: now + (k + 1) * 3600,
                        temp: if code == 66 {
                            0.
                        } else {
                            16. - (h as f64 - 13.).abs()
                        },
                        mm,
                        gust,
                        code: Some(code),
                        chance: Some(if mm > 0. { 80 } else { 5 }),
                    }
                })
                .collect();
            Site {
                hours,
                grid: [lon, lat],
            }
        })
        .collect();
    Snapshot {
        sites,
        fetched: now,
    }
}

pub struct Coverage(Vec<usize>);
impl Coverage {
    pub fn new(leg: &Leg) -> Self {
        let mut sites = vec![];
        for pair in leg.line.windows(2) {
            let mid = [0, 1].map(|i| (pair[0][i] + pair[1][i]) / 2.);
            let (i, d) = PLACES
                .iter()
                .enumerate()
                .map(|(i, &(_, y, x))| (i, km(mid, [x, y])))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .unwrap();
            if d > 6. {
                return Self(vec![]);
            }
            if !sites.contains(&i) {
                sites.push(i)
            }
        }
        Self(sites)
    }
}

#[derive(Clone)]
pub struct Reading {
    pub risk: Risk,
    pub reason: Reason,
    pub temp: f64,
    pub gust: f64,
    pub mm: f64,
    pub chance: u8,
    pub code: u8,
    pub area: usize,
    pub values: Vec<Forecast>,
    pub start: i64,
}
pub struct Calendar<'a> {
    pub now: i64,
    pub data: Option<&'a Snapshot>,
    pub coverage: [Coverage; 2],
}
pub type Week = Vec<(i32, Date, [Period; 2])>;

impl Calendar<'_> {
    pub fn week(&self) -> Week {
        let first = weekday(date_at(self.now, 0)) as i32;
        (-first..8)
            .map(|offset| {
                let date = date_at(self.now, offset);
                (offset, date, [0, 1].map(|i| self.leg(date, i)))
            })
            .collect()
    }

    pub fn at(&self, date: Date, m: u32, dir: usize) -> Option<Reading> {
        let s = self.data?;
        let t = departure::instant(&date.to_string(), &clock(m))?;
        if !(0..4500).contains(&(self.now - s.fetched))
            || t + 3600 <= self.now
            || s.sites.len() != PLACES.len()
        {
            return None;
        }
        let start = t - t % 3600;
        let sites = &self.coverage[dir].0;
        let mut values = Vec::new();
        let mut selected = vec![];
        for (index, site) in s.sites.iter().enumerate() {
            let mut pair = vec![];
            for end in [
                start + 3600,
                if t == start {
                    start + 3600
                } else {
                    start + 7200
                },
            ] {
                let h = site.hours.iter().find(|h| h.end == end)?;
                pair.push(Forecast {
                    mm: h.mm,
                    chance: h.chance?,
                    gust: h.gust,
                    temp: h.temp,
                    code: h.code?,
                });
            }
            if sites.contains(&index) {
                selected.extend_from_slice(&pair)
            }
            values.extend(pair);
        }
        let (risk, reason, worst) = assess(&selected, false);
        let focus = selected.get(worst)?;
        let mut area = sites.clone();
        area.sort_unstable();
        Some(Reading {
            risk,
            reason,
            temp: focus.temp,
            code: focus.code,
            area: area[worst / 2],
            gust: selected.iter().map(|v| v.gust).fold(0., f64::max),
            mm: selected.iter().map(|v| v.mm).fold(0., f64::max),
            chance: selected.iter().map(|v| v.chance).max()?,
            values,
            start,
        })
    }
    pub fn leg(&self, date: Date, dir: usize) -> Period {
        let (from, to) = WINDOWS[dir];
        let mut best = None;
        let mut current = None;
        let mut problem = None;
        let mut passed = true;
        let mut missing = false;
        for m in (from..=to).step_by(30) {
            if departure::instant(&date.to_string(), &clock(m)).is_some_and(|t| t < self.now) {
                continue;
            }
            passed = false;
            let reading = self.at(date, m, dir);
            if reading.as_ref().is_some_and(|w| w.risk == Risk::Go) {
                let start = *current.get_or_insert(m);
                if best.is_none_or(|(a, b)| m - start > b - a) {
                    best = Some((start, m))
                }
            } else {
                current = None;
                if let Some(w) = reading {
                    if problem.is_none_or(|(_, risk, _)| w.risk > risk) {
                        problem = Some((m, w.risk, w.reason))
                    }
                } else {
                    missing = true;
                }
            }
        }
        Period {
            best,
            problem,
            passed,
            missing,
        }
    }
}
pub struct Period {
    pub best: Option<(u32, u32)>,
    pub problem: Option<(u32, Risk, Reason)>,
    pub passed: bool,
    pub missing: bool,
}
impl Period {
    pub fn range(&self) -> Option<String> {
        match self.best {
            Some((a, b)) if a != b => Some(format!("{}–{}", clock(a), clock(b))),
            Some((a, _)) => Some(clock(a)),
            None => None,
        }
    }
}

#[test]
fn round_trip_windows() {
    let now = departure::instant("2026-12-14", "06:00").unwrap();
    let s = scenario(now);
    let [a, b] = crate::roads::PUBLIC;
    let legs = crate::roads::both(a, b).unwrap();
    let c = Calendar {
        now,
        data: Some(&s),
        coverage: legs.each_ref().map(Coverage::new),
    };
    let d = date_at(now, 0);
    assert_eq!(c.leg(d, 0).range().as_deref(), Some("08:00–09:30"));
    assert_eq!(c.leg(d, 1).range().as_deref(), Some("18:00–20:00"));
    assert_eq!(c.leg(date_at(now, 2), 0).best, None);
    assert_eq!(c.at(d, 17 * 60, 1).unwrap().reason, Reason::Storm);
    let expired = Calendar {
        now: now + 4501,
        ..c
    };
    assert!(expired.leg(d, 1).missing);
    assert!(parse_points("NaN,2|41,2").is_none());
}

#[test]
fn midnight_half_hour_and_gaps_are_explicit() {
    let now = departure::instant("2026-12-14", "06:00").unwrap();
    let mut snapshot = scenario(now);
    let date = date_at(now, 0);
    let tomorrow = date_at(now, 1);
    let covered = || [Coverage(vec![3]), Coverage(vec![3])];
    let calendar = Calendar {
        now,
        data: Some(&snapshot),
        coverage: covered(),
    };
    assert_eq!(calendar.at(date, 15 * 60, 1).unwrap().risk, Risk::Go);
    assert_eq!(
        calendar.at(date, 15 * 60 + 30, 1).unwrap().reason,
        Reason::Rain
    );
    assert_eq!(
        calendar.at(tomorrow, 0, 1).unwrap().start,
        departure::instant("2026-12-15", "00:00").unwrap()
    );
    assert!(calendar.at(date, 0, 1).is_none());
    let missing = Calendar {
        now,
        data: Some(&snapshot),
        coverage: [Coverage(vec![]), Coverage(vec![])],
    };
    assert!(missing.leg(date, 0).best.is_none());
    snapshot.sites[3].hours[10].chance = None;
    let gap = Calendar {
        now,
        data: Some(&snapshot),
        coverage: covered(),
    };
    assert!(gap.at(date, 15 * 60 + 30, 1).is_none());
    assert!(gap.leg(date, 1).missing);
}
