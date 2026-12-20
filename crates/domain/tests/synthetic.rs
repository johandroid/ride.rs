use domain::*;
#[test]
fn isolated_hazard() {
    let mut samples = [Sample::dry(); 30];
    let policy = Policy::default();
    let verdict = |s: &[Sample], car| evaluate(s, car, policy).0;
    assert_eq!(verdict(&samples, false), Risk::Go);
    samples[17].rain = 0.4;
    assert_eq!(verdict(&samples, false), Risk::Alternative);
    assert_eq!(verdict(&samples, true), Risk::Caution);
    samples[17].inside = true;
    assert_eq!(verdict(&samples, false), Risk::Go);
    samples[17].closed = true;
    samples[0].fresh = false;
    assert_eq!(verdict(&samples, false), Risk::Avoid);
    samples[17].closed = false;
    assert_eq!(verdict(&samples, false), Risk::Unknown);
}
#[test]
fn exposed() {
    let mut s = Sample::dry();
    s.gust = 65.;
    assert_eq!(evaluate(&[s], false, Policy::default()).0, Risk::Avoid);
    assert!((crosswind(50., 350., 80.) - 50.).abs() < 0.01);
    s.gust = 0.;
    s.temp = -1.;
    assert_eq!(evaluate(&[s], false, Policy::default()).0, Risk::Caution);
    s.rain = 0.1;
    assert_eq!(evaluate(&[s], false, Policy::default()).0, Risk::Avoid);
}
