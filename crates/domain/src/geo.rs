pub type Point = [f64; 2];
pub fn valid([lon, lat]: Point) -> bool {
    (-180.0..=180.).contains(&lon) && (-85.0..=85.).contains(&lat)
}
pub fn km(a: Point, b: Point) -> f64 {
    let x = (a[0] - b[0]).to_radians() / 2.;
    let y = (a[1] - b[1]).to_radians() / 2.;
    12742.
        * (y.sin().powi(2) + a[1].to_radians().cos() * b[1].to_radians().cos() * x.sin().powi(2))
            .sqrt()
            .min(1.)
            .asin()
}
/// Regional routes only. Interpolate within each road edge, never across missing legs.
pub fn sample(line: &[Point]) -> Option<Vec<Point>> {
    if line.len() < 2 || line.len() > 50000 || !line.iter().copied().all(valid) {
        return None;
    }
    let mut dist = vec![0.];
    for pair in line.windows(2) {
        let len = km(pair[0], pair[1]);
        if (pair[0][0] - pair[1][0]).abs() > 180. {
            return None;
        }
        dist.push(dist.last()? + len);
    }
    let total = *dist.last()?;
    if !(0.01..=800.).contains(&total) {
        return None;
    }
    let count = ((total / 1.5).ceil() as usize + 1).clamp(30, 512);
    Some(
        (0..count)
            .map(|i| {
                let target = total * (i as f64 / (count - 1) as f64);
                let j = dist.partition_point(|&d| d < target).max(1);
                let ratio = if target == 0. {
                    0.
                } else {
                    (target - dist[j - 1]) / (dist[j] - dist[j - 1])
                };
                [0, 1].map(|n| line[j - 1][n] + ratio * (line[j][n] - line[j - 1][n]))
            })
            .collect(),
    )
}
pub fn distinct(a: &[Point], b: &[Point]) -> bool {
    // Compare progress along densely sampled lines, with tolerance for differing step lengths.
    a.iter()
        .filter(|&&p| b.iter().all(|&q| km(p, q) > 1.))
        .count()
        * 5
        > a.len()
}
