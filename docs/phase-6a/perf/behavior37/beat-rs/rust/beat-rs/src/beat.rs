pub fn beat(t: f64) -> f64 {
    let tau = (t * 1.18) % 1.0;
    (-((tau - 0.12) * 14.0).powi(2)).exp() + 0.68 * (-((tau - 0.3) * 16.0).powi(2)).exp()
}
