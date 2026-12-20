use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
pub const HORIZON: i64 = 5 * 86400;

pub fn fields(ts: i64) -> (String, String) {
    let z = Timestamp::from_second(ts)
        .expect("bounded forecast time")
        .in_tz("Europe/Madrid")
        .expect("bundled timezone");
    (
        z.strftime("%Y-%m-%d").to_string(),
        z.strftime("%H:%M").to_string(),
    )
}

pub fn instant(date: &str, time: &str) -> Option<i64> {
    if date.len() != 10 || time.len() != 5 {
        return None;
    }
    let local = DateTime::strptime("%Y-%m-%d %H:%M", format!("{date} {time}")).ok()?;
    // Never silently move a non-existent time or pick one of two repeated hours.
    Some(
        TimeZone::get("Europe/Madrid")
            .ok()?
            .to_ambiguous_zoned(local)
            .unambiguous()
            .ok()?
            .timestamp()
            .as_second(),
    )
}
pub fn valid(date: &str, time: &str, now: i64) -> Option<i64> {
    let ts = instant(date, time)?;
    (now - now % 60..=latest(now)).contains(&ts).then_some(ts)
}
pub fn latest(now: i64) -> i64 {
    // Keep both full forecast intervals inside the five-day horizon.
    let limit = now + HORIZON;
    limit - limit % 3600 - 3600 - 60
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn synthetic_limits() {
        let now = instant("2026-12-16", "17:30").unwrap();
        assert!(valid("2026-12-16", "17:29", now).is_none());
        assert!(valid("2026-12-21", "15:59", now).is_some());
        assert!(valid("2026-12-21", "16:00", now).is_none());
        assert!(valid("2026-12-22", "00:00", now).is_none());
        assert!(instant("2026-03-29", "02:30").is_none());
        assert!(instant("2026-10-25", "02:30").is_none());
        assert!(instant("2026-12-32", "12:00").is_none());
    }
}
