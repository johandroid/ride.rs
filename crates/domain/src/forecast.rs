//! Forecast-only assessment. No road status or observations inferred.
use crate::{Policy, Reason, Risk};
#[derive(Debug, Clone, Copy)]
pub struct Forecast {
    pub mm: f64,
    pub chance: u8,
    pub gust: f64,
    pub temp: f64,
    pub code: u8,
}

pub fn assess(hours: &[Forecast], car: bool) -> (Risk, Reason, usize) {
    use Reason::*;
    use Risk::*;
    let policy = Policy::default();
    let threshold = if car { policy.car } else { policy.bike };
    hours
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let (risk, reason) = match h.code {
                95 | 96 | 99 => (Avoid, Storm),
                71 | 73 | 75 | 77 | 85 | 86 => (Avoid, Snow),
                56 | 57 | 66 | 67 => (Avoid, IceRisk),
                _ if h.temp <= 1. && h.mm > 0. => (Avoid, IceRisk),
                _ if h.gust >= threshold + 20. => (Avoid, Wind),
                _ if h.mm >= policy.rain && !car => (Alternative, Rain),
                45 | 48 => (Caution, Visibility),
                _ if h.mm > 0. => (Caution, Rain),
                _ if h.gust >= threshold => (Caution, Wind),
                _ if h.temp <= 1. => (Caution, Cold),
                _ if h.chance >= 40 => (Caution, Probability),
                _ => (Go, Clear),
            };
            (risk, reason, i)
        })
        .max_by_key(|x| x.0)
        .unwrap_or((Unknown, Missing, 0))
}
