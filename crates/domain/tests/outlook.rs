use domain::{Reason, Risk, forecast::*};
#[test]
fn synthetic_peak_and_missing() {
    let dry = Forecast {
        mm: 0.,
        chance: 10,
        gust: 20.,
        temp: 14.,
        code: 1,
    };
    let wet = Forecast { mm: 0.3, ..dry };
    assert_eq!(assess(&[dry, wet], false).0, Risk::Alternative);
    assert_eq!(assess(&[dry, wet], true).0, Risk::Caution);
    assert_eq!(
        assess(&[dry, Forecast { chance: 65, ..dry }], false).1,
        Reason::Probability
    );
    assert_eq!(assess(&[Forecast { code: 95, ..dry }], true).0, Risk::Avoid);
    assert_eq!(assess(&[], false).0, Risk::Unknown);
    assert_eq!(
        assess(&[Forecast { temp: -2., ..wet }], false).1,
        Reason::IceRisk
    );
}
