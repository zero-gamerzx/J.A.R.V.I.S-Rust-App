pub fn visible_axis(x: f64, width: f64, origin: f64, extent: f64) -> Result<bool, String> {
    let end = x + width;
    let edge = origin + extent;
    Ok(!end.is_nan() && !edge.is_nan() && end.min(edge) - x.max(origin) >= 48.0)
}
