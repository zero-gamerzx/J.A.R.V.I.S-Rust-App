pub fn dimension(value: f64, min: f64) -> f64 {
    if value.is_nan() {
        value
    } else {
        value.round().max(min)
    }
}
pub fn width(value: f64) -> Result<f64, String> {
    Ok(dimension(value, 400.))
}
pub fn height(value: f64) -> Result<f64, String> {
    Ok(dimension(value, 620.))
}
