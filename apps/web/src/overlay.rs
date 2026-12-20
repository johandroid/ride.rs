//! Map forecast areas to route edges, not to the location of a sensor.
use crate::weather::{PLACES, Window};
use domain::{
    Reason, Risk,
    forecast::{Forecast, assess},
    geo::{Point, km},
};

#[derive(Debug)]
pub struct Stretch {
    pub first: usize,
    pub last: usize,
    pub reason: Reason,
    pub risk: Risk,
    pub places: Vec<usize>,
    pub anchor: Point,
    pub gust: f64,
    pub mm: f64,
    pub chance: u8,
    pub temp: f64,
}

pub fn stretches(line: &[Point], w: &Window) -> Vec<Stretch> {
    group(line, &w.values)
}

pub fn group(line: &[Point], values: &[Forecast]) -> Vec<Stretch> {
    let mut out: Vec<Stretch> = vec![];
    let mut distance = vec![0.];
    let results = values
        .as_chunks::<2>()
        .0
        .iter()
        .map(|h| assess(h, false))
        .collect::<Vec<_>>();
    for (i, pair) in line.windows(2).enumerate() {
        distance.push(distance[i] + km(pair[0], pair[1]));
        let mid = [0, 1].map(|j| (pair[0][j] + pair[1][j]) * 0.5);
        let Some((site, d)) = PLACES
            .iter()
            .enumerate()
            .map(|(j, &(_, lat, lon))| (j, km(mid, [lon, lat])))
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            continue;
        };
        if d > 6. {
            continue;
        }
        let Some(&(risk, reason, _)) = results.get(site) else {
            continue;
        };
        if risk == Risk::Go {
            continue;
        }
        if !out
            .last()
            .is_some_and(|s| s.last == i && s.reason == reason && s.risk == risk)
        {
            out.push(Stretch {
                first: i,
                last: i,
                reason,
                risk,
                places: vec![],
                anchor: mid,
                gust: 0.,
                mm: 0.,
                chance: 0,
                temp: f64::INFINITY,
            });
        }
        let s = out.last_mut().unwrap();
        s.last = i + 1;
        if !s.places.contains(&site) {
            s.places.push(site);
            for h in &values[2 * site..2 * site + 2] {
                s.gust = s.gust.max(h.gust);
                s.mm = s.mm.max(h.mm);
                s.chance = s.chance.max(h.chance);
                s.temp = s.temp.min(h.temp);
            }
        }
    }
    for s in &mut out {
        let midpoint = (distance[s.first] + distance[s.last]) / 2.;
        let j = distance.partition_point(|d| *d < midpoint).max(1);
        let ratio =
            (midpoint - distance[j - 1]) / (distance[j] - distance[j - 1]).max(f64::EPSILON);
        s.anchor = [0, 1].map(|k| line[j - 1][k] + ratio * (line[j][k] - line[j - 1][k]));
    }
    out
}

#[test]
fn synthetic_weather_is_sparse() {
    let dry = Forecast {
        mm: 0.,
        chance: 0,
        gust: 12.,
        temp: 15.,
        code: 0,
    };
    let line = [
        [2.01, 41.56],
        [2.012, 41.56],
        [2.014, 41.56],
        [2.016, 41.56],
    ];
    let mut values = [dry; 16];
    assert!(group(&line, &values).is_empty());
    values[0].gust = 60.;
    let segments = group(&line, &values);
    assert_eq!(segments.len(), 1);
    assert_eq!((segments[0].first, segments[0].last), (0, 3));
    assert_eq!(segments[0].reason, Reason::Wind);
    assert!(group(&[[1., 42.], [1.01, 42.]], &values).is_empty());
}
