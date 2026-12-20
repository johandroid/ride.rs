//! Synthetic stress cases with abstract indices. No road geometry or travel times.
use domain::{Policy, Reason, Risk, Sample, evaluate};
pub const NAMES: &str = include_str!("../../../config/corridors.txt");
pub struct Report {
    pub risk: Risk,
    pub reason: Reason,
    pub point: usize,
    pub samples: [Sample; 30],
    pub rain: f64,
    pub gust: f64,
}
pub fn report(
    route: usize,
    day: usize,
    hour: usize,
    car: bool,
    reverse: bool,
    policy: Policy,
) -> Report {
    let mut samples = [Sample::dry(); 30];
    // Two consecutive hourly bins. Retain the worst conditions in the window.
    for h in hour..=hour + 1 {
        let cycle = (day * 3 + h + route * 2) % 12;
        for (i, s) in samples.iter_mut().enumerate() {
            let j = if reverse { 29 - i } else { i };
            if (11..15).contains(&j) && cycle >= 9 {
                s.rain = s.rain.max((cycle - 8) as f64 * 0.4)
            }
            if (18..21).contains(&j) {
                s.gust = s
                    .gust
                    .max(18. + (cycle % 5) as f64 * 6. + [0., 12., 4.][route])
            }
            if route == 2 && day == 0 && h < 9 && j == 6 {
                s.fresh = false;
            }
        }
    }
    let (risk, reason, point) = evaluate(&samples, car, policy);
    Report {
        risk,
        reason,
        point,
        rain: samples.iter().map(|s| s.rain).fold(0., f64::max),
        gust: samples.iter().map(|s| s.gust).fold(0., f64::max),
        samples,
    }
}
