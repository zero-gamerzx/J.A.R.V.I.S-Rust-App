//! Windows compositor counters only. No window contents or input are collected.
#[cfg(windows)]
fn main() -> std::io::Result<()> {
    use std::{
        io::{BufWriter, Write},
        time::{Duration, Instant},
    };
    use windows_sys::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmGetCompositionTimingInfo};
    let seconds = std::env::args()
        .nth(1)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(65)
        .min(3600);
    let mut out = BufWriter::new(std::io::stdout().lock());
    writeln!(
        out,
        "elapsed_us,refresh,composed,submitted,confirmed,displayed,dropped,missed,vblank_qpc,display_qpc,frequency_num,frequency_den"
    )?;
    let start = Instant::now();
    let mut last = None;
    while start.elapsed() < Duration::from_secs(seconds) {
        let mut info = DWM_TIMING_INFO {
            cbSize: std::mem::size_of::<DWM_TIMING_INFO>() as u32,
            ..Default::default()
        };
        // SAFETY: null requests desktop timing and info is sized, initialized, and exclusively borrowed.
        let hr = unsafe { DwmGetCompositionTimingInfo(std::ptr::null_mut(), &mut info) };
        if hr < 0 {
            return Err(std::io::Error::other(format!("DWM timing failed {hr:x}")));
        }
        let refresh = info.cRefresh;
        if last != Some(refresh) {
            let values = [
                refresh,
                info.cFrame,
                info.cFrameSubmitted,
                info.cFrameConfirmed,
                info.cFramesDisplayed,
                info.cFramesDropped,
                info.cFramesMissed,
                info.qpcVBlank,
                info.qpcFrameDisplayed,
                info.rateRefresh.uiNumerator.into(),
                info.rateRefresh.uiDenominator.into(),
            ];
            write!(out, "{}", start.elapsed().as_micros())?;
            for v in values {
                write!(out, ",{v}")?;
            }
            writeln!(out)?;
            last = Some(refresh);
        }
        std::thread::sleep(Duration::from_millis(4));
    }
    out.flush()
}
#[cfg(not(windows))]
fn main() {
    eprintln!("Windows compositor timing is unavailable");
}
