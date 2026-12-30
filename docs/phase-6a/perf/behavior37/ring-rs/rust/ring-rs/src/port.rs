#![forbid(unsafe_code)]

pub fn calculate_ring_speed(w: serde_json::Value) -> Result<f64, String> {
    // JS property access on null throws. Missing numeric operands yield NaN.
    if w.is_null() {
        return Err("TypeError: Cannot read properties of null (reading 'IDLE')".into());
    }
    let weight = |key: &str| -> Result<f64, String> {
        if w.get(key).is_none() {
            return Ok(f64::NAN);
        }
        let value = &w[key];
        match value["$num"].as_str() {
            Some("NaN") => Ok(f64::NAN),
            Some("Infinity") => Ok(f64::INFINITY),
            Some("-Infinity") => Ok(f64::NEG_INFINITY),
            Some("-0") => Ok(-0.0),
            _ => value.as_f64().ok_or_else(|| format!("invalid {key}")),
        }
    };
    Ok(0.25 * weight("IDLE")?
        + 0.6 * weight("LISTENING")?
        + 2.4 * weight("THINKING")?
        + 0.9 * weight("SPEAKING")?
        + 1.15 * weight("WEB_SEARCH")?
        + 1.5 * weight("DEEP_RESEARCH")?
        + 0.7 * weight("CODING")?
        + 0.4 * weight("VISION_SCAN")?
        + 1.3 * weight("MEMORY_SYNC")?
        + 2.8 * weight("EXECUTING_TOOL")?
        + 2.2 * weight("ALERT")?)
}
