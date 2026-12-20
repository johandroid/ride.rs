use crate::t;
use domain::{Reason, Risk};
use topcoat::l10n::{Locale, locale};
pub(crate) fn language(code: &str) -> (&'static str, Locale) {
    match code {
        "ca" => ("ca", locale!("ca")),
        "da" => ("da", locale!("da")),
        "pt" => ("pt", locale!("pt")),
        "fi" => ("fi", locale!("fi")),
        "en" => ("en", locale!("en")),
        _ => ("es", locale!("es")),
    }
}
pub(crate) fn verdict(r: Risk, l: &Locale) -> String {
    match r {
        Risk::Go => t!(go).resolve_in(l),
        Risk::Caution => t!(caution).resolve_in(l),
        Risk::Avoid => t!(avoid).resolve_in(l),
        Risk::Alternative => t!(train).resolve_in(l),
        Risk::Unknown => t!(unknown).resolve_in(l),
    }
    .to_string()
}
pub(crate) fn explanation(r: Reason, l: &Locale) -> String {
    match r {
        Reason::Wind => t!(wind).resolve_in(l),
        Reason::Rain => t!(rain).resolve_in(l),
        Reason::Clear => t!(clear).resolve_in(l),
        _ => t!(missing).resolve_in(l),
    }
    .to_string()
}
pub(crate) fn decimal(x: f64, code: &str) -> String {
    let s = format!("{x:.1}");
    if code == "en" { s } else { s.replace('.', ",") }
}
pub(crate) fn madrid(ts: i64) -> String {
    jiff::Timestamp::from_second(ts)
        .expect("bounded time")
        .in_tz("Europe/Madrid")
        .expect("bundled timezone")
        .strftime("%d/%m %H:%M %Z")
        .to_string()
}
pub(crate) fn weather_reason(reason: Reason, l: &Locale) -> String {
    match reason {
        Reason::Wind => t!(wind).resolve_in(l),
        Reason::Rain => t!(rain).resolve_in(l),
        Reason::Cold => t!(low_temp).resolve_in(l),
        Reason::Storm => t!(storm).resolve_in(l),
        Reason::Snow => t!(snow).resolve_in(l),
        Reason::IceRisk => t!(freeze).resolve_in(l),
        Reason::Visibility => t!(fog).resolve_in(l),
        Reason::Probability => t!(probability).resolve_in(l),
        Reason::Clear => t!(dry).resolve_in(l),
        _ => t!(missing).resolve_in(l),
    }
    .to_string()
}
#[test]
fn madrid_dst() {
    assert!(madrid(1774746000).contains("03:00"));
}
#[test]
fn translation_keys() {
    let keys = |s: &'static str| {
        s.lines()
            .filter_map(|line| line.split_once(" = "))
            .map(|(key, value)| {
                assert!(!value.is_empty());
                key
            })
            .collect::<std::collections::BTreeSet<_>>()
    };
    let es = keys(include_str!("l10n/es.ftl"));
    for lang in [
        include_str!("l10n/ca.ftl"),
        include_str!("l10n/en.ftl"),
        include_str!("l10n/da.ftl"),
        include_str!("l10n/pt.ftl"),
        include_str!("l10n/fi.ftl"),
    ] {
        assert_eq!(keys(lang), es)
    }
}
