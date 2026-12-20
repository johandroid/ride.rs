#![forbid(unsafe_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risk {
    Go,
    Caution,
    Alternative,
    Unknown,
    Avoid,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Clear,
    Cold,
    Rain,
    Wind,
    Visibility,
    IceRisk,
    Ice,
    Snow,
    Closed,
    Missing,
    Probability,
    Storm,
}
#[derive(Clone, Copy)]
pub struct Sample {
    pub rain: f64,
    pub gust: f64,
    pub temp: f64,
    pub visibility: u32,
    pub fresh: bool,
    pub closed: bool,
    pub inside: bool,
    pub ice: bool,
    pub snow: bool,
}
impl Sample {
    /// Synthetic scenario only.
    pub fn dry() -> Self {
        Self {
            rain: 0.,
            gust: 18.,
            temp: 15.,
            visibility: 10000,
            fresh: true,
            closed: false,
            inside: false,
            ice: false,
            snow: false,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Policy {
    pub rain: f64,
    pub bike: f64,
    pub car: f64,
    pub visibility: u32,
}
impl Default for Policy {
    fn default() -> Self {
        Self {
            rain: 0.1,
            bike: 35.,
            car: 60.,
            visibility: 500,
        }
    }
}
pub fn crosswind(speed: f64, heading: f64, from: f64) -> f64 {
    speed * (from - heading).to_radians().sin().abs()
}
pub fn evaluate(samples: &[Sample], car: bool, p: Policy) -> (Risk, Reason, usize) {
    use Reason::*;
    use Risk::*;
    samples
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let threshold = if car { p.car } else { p.bike };
            let (r, why) = if !s.fresh {
                (Unknown, Missing)
            } else if s.closed {
                (Avoid, Closed)
            } else if s.ice {
                (Avoid, Ice)
            } else if s.snow {
                (Avoid, Snow)
            } else if s.visibility < 100 {
                (Avoid, Visibility)
            } else if s.inside {
                (Go, Clear)
            } else if !s.temp.is_finite()
                || !(0.0..=1000.).contains(&s.rain)
                || !(0.0..=500.).contains(&s.gust)
            {
                (Unknown, Missing)
            } else if s.rain > 0. && s.temp <= 1. {
                (Avoid, IceRisk)
            } else if s.gust >= threshold + 20. {
                (Avoid, Wind)
            } else if s.rain >= p.rain && !car {
                (Alternative, Rain)
            } else if s.visibility < p.visibility {
                (Caution, Visibility)
            } else if s.rain > 0. {
                (Caution, Rain)
            } else if s.gust >= threshold {
                (Caution, Wind)
            } else if s.temp <= 1. {
                (Caution, Cold)
            } else {
                (Go, Clear)
            };
            (r, why, i)
        })
        .max_by_key(|(r, w, _)| (*r, *w == Closed))
        .unwrap_or((Unknown, Missing, 0))
}
pub mod forecast;
pub mod geo;
