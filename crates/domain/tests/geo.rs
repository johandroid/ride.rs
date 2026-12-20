use domain::geo::*;
#[test]
fn synthetic_geometry() {
    assert!(sample(&[[181., 0.], [0., 0.]]).is_none());
    assert!(sample(&[[0., 0.], [0., 0.]]).is_none());
    let a = sample(&[[1., 41.], [3., 41.]]).unwrap();
    assert!(a.len() > 30 && a.len() <= 512);
    assert!(!distinct(&a, &a));
    assert!(distinct(
        &a,
        &sample(&[[1., 41.], [2., 41.1], [3., 41.]]).unwrap()
    ));
}
