include!("beat.rs");
pub fn calculate_cardiac_beat(elapsed_time: f64) -> Result<f64, String> {
    Ok(beat(elapsed_time))
}
