use iced::{futures::channel::mpsc, window};
use std::sync::atomic::{AtomicBool, Ordering};
use std::{ptr::null_mut, time::Instant};
use windows_sys::Win32::{Graphics::Dwm::DwmFlush, UI::WindowsAndMessaging::*};

use std::sync::Arc;

// Only this producer and its in-flight message own the permit. Discarding
// a message releases it, even if Iced cancels the subscription during a route
// change. A previous subscription cannot hold the next producer's permit.
#[derive(Default)]
struct FrameGate(Arc<()>);
impl FrameGate {
    fn acquire(&self) -> Option<Arc<()>> {
        (Arc::strong_count(&self.0) == 1).then(|| Arc::clone(&self.0))
    }
}

#[test]
fn canceled_ticks_cannot_block_new_subscription() {
    let old = FrameGate::default();
    let tick = old.acquire().unwrap();
    let queued = tick.clone();
    drop(tick);
    assert!(old.acquire().is_none());
    let next = FrameGate::default();
    assert!(next.acquire().is_some());
    drop(queued);
    assert!(old.acquire().is_some());
}

static INPUT: AtomicBool = AtomicBool::new(false);
static PAINTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

pub fn painted() {
    PAINTS.fetch_add(1, Ordering::Relaxed);
}

#[derive(Default)]
struct PaintWatch(Option<usize>);

impl PaintWatch {
    fn stalled(&mut self, count: usize) -> bool {
        self.0.replace(count) == Some(count)
    }
}

#[test]
fn wake_only_after_a_missed_paint() {
    let mut watch = PaintWatch::default();
    assert!(!watch.stalled(0));
    assert!(!watch.stalled(1));
    assert!(watch.stalled(1));
    assert!(!watch.stalled(2));
}

#[derive(Default)]
struct SyncPacing {
    previous: Option<usize>,
    drain: u8,
    cooldown: u8,
}

impl SyncPacing {
    // Input wakes Iced directly. Give those paints two refresh slots to
    // clear the FIFO. During sustained input reserve at least four of every
    // six slots for ordinary animation scheduling.
    fn request(&mut self, paints: usize, input: bool) -> bool {
        self.cooldown = self.cooldown.saturating_sub(1);
        if input && self.cooldown == 0 {
            self.cooldown = 6;
            self.drain = 2;
        }
        let previous = self.previous.take();
        if self.drain > 0 {
            self.drain -= 1;
            return false;
        }
        // Acquisition precedes prepare. Retry after one refresh if the
        // image is pending or another paint consumed the presentation slot.
        if previous.is_some_and(|last| paints.wrapping_sub(last) != 1) {
            return false;
        }
        self.previous = Some(paints);
        true
    }
}

#[test]
fn synchronized_pacing_recovers_and_preserves_motion() {
    let mut p = SyncPacing::default();
    assert!(p.request(usize::MAX, false));
    assert!(p.request(0, false));
    assert!(!p.request(0, false));
    assert!(p.request(0, false));
    assert!(!p.request(2, false));
    for i in 0..24 {
        assert_eq!(p.request(i, true), i % 6 >= 2);
    }
}

/// Never block the input thread on the compositor.
pub fn ticks(
    &(backdrop_only, deadline): &(bool, Option<Instant>),
) -> mpsc::Receiver<(Instant, Arc<()>)> {
    let gate = FrameGate::default();
    let (mut tx, rx) = mpsc::channel(0);
    let measure = std::env::var_os("PROBE_OUT").is_some();
    std::thread::spawn(move || {
        let mut watch = PaintWatch::default();
        let synchronized = std::env::var("ICED_PRESENT_MODE").as_deref() == Ok("vsync");
        let mut pacing = SyncPacing::default();
        loop {
            if tx.is_closed() {
                break;
            }
            let h: windows_sys::Win32::Foundation::HWND =
                SHELL_HWND.load(Ordering::Relaxed) as *mut _;
            // SAFETY: visibility queries do not retain the HWND or dereference it in Rust.
            if SUSPENDED.load(Ordering::Relaxed)
                || !h.is_null() && unsafe { IsIconic(h) != 0 || IsWindowVisible(h) == 0 }
            {
                std::thread::sleep(std::time::Duration::from_millis(100));
                continue;
            }
            let start = Instant::now();
            // SAFETY: DwmFlush takes no pointers and runs on a dedicated thread.
            if unsafe { DwmFlush() } < 0 {
                std::thread::sleep(std::time::Duration::from_millis(16));
            }
            let now = Instant::now();
            if measure {
                super::record_delay("compositor_wait", start, now);
            }
            if tx.is_closed() {
                break;
            }
            if synchronized
                && !pacing.request(
                    PAINTS.load(Ordering::Relaxed),
                    INPUT.swap(false, Ordering::Relaxed),
                )
            {
                continue;
            }
            // Only the background shader animates here. Repaint the existing
            // widget tree without routing a redundant model update through
            // the executor. Input still uses the normal Iced event path.
            if backdrop_only && !h.is_null() && deadline.is_none_or(|end| now < end) {
                // SAFETY: invalidate only our watched window, without erasing
                // its background or retaining a pointer to a rectangle.
                let requested = unsafe { InvalidateRect(h, std::ptr::null(), 0) } != 0;
                if measure {
                    super::record_delay("invalidate", now, Instant::now());
                }
                // WM_PAINT can be coalesced. If the previous request has not
                // reached prepare by this refresh, wake the UI via the bounded tick.
                if requested && !watch.stalled(PAINTS.load(Ordering::Relaxed)) {
                    continue;
                }
            }
            if let Some(permit) = gate.acquire() {
                let _ = tx.try_send((now, permit));
            }
        }
    });
    rx
}

/// Operating-system controls for the F4 comparison. Owned and destroyed by
/// the Iced parent HWND. Do not expose handles outside this UI-thread call.
pub fn fields(window: &dyn window::Window, page: &str) -> Result<(), String> {
    use window::raw_window_handle::RawWindowHandle;
    let RawWindowHandle::Win32(handle) =
        window.window_handle().map_err(|e| e.to_string())?.as_raw()
    else {
        return Err("Expected Windows HWND".into());
    };
    let parent = handle.hwnd.get() as *mut _;
    // SAFETY: window::run keeps the HWND alive on its owning thread. All
    // strings are terminated UTF-16, and IDs are local to this parent.
    unsafe {
        for (id, class, label, y, h, style) in [
            (
                205,
                windows_sys::w!("STATIC"),
                windows_sys::w!(
                    "Keyboard help\r\n\r\nF2   Route map\r\nF3   Text comparison\r\nF4   Native text controls\r\nF5   Toggle dashboard focus\r\nF6   Cycle dashboard compute mode\r\nF7   Terminal\r\nF9   Focus transcript input on wide dashboard\r\nEscape   Return to dashboard"
                ),
                128,
                240,
                WS_BORDER,
            ),
            (
                201,
                windows_sys::w!("STATIC"),
                windows_sys::w!("Single line"),
                128,
                24,
                0,
            ),
            (
                202,
                windows_sys::w!("EDIT"),
                windows_sys::w!(""),
                152,
                35,
                ES_AUTOHSCROLL as u32 | WS_BORDER | WS_TABSTOP,
            ),
            (
                203,
                windows_sys::w!("STATIC"),
                windows_sys::w!("Multiline"),
                200,
                24,
                0,
            ),
            (
                204,
                windows_sys::w!("EDIT"),
                windows_sys::w!(""),
                224,
                140,
                (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32
                    | WS_VSCROLL
                    | WS_BORDER
                    | WS_TABSTOP,
            ),
        ] {
            let show = if id == 205 {
                page == "HELP"
            } else {
                page == "NATIVE"
            };
            let mut child = GetDlgItem(parent, id);
            if child.is_null() && show {
                child = CreateWindowExW(
                    0,
                    class,
                    label,
                    WS_CHILD | style,
                    32,
                    y,
                    480,
                    h,
                    parent,
                    id as usize as *mut _,
                    null_mut(),
                    null_mut(),
                );
                if child.is_null() {
                    return Err(std::io::Error::last_os_error().to_string());
                }
            }
            if !child.is_null() {
                ShowWindow(child, if show { SW_SHOW } else { SW_HIDE });
            }
        }
    }
    Ok(())
}

static SHELL_HWND: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

pub fn watch(window: &dyn window::Window) -> Result<(), String> {
    use window::raw_window_handle::RawWindowHandle;
    let RawWindowHandle::Win32(handle) =
        window.window_handle().map_err(|e| e.to_string())?.as_raw()
    else {
        return Err("Expected Windows HWND".into());
    };
    // SAFETY: install on the owner thread using the live window handle.
    if unsafe { SetWindowSubclass(handle.hwnd.get() as HWND, Some(shell_proc), 1, 0) } == 0 {
        return Err(std::io::Error::last_os_error().to_string());
    }
    SHELL_HWND.store(handle.hwnd.get(), Ordering::Relaxed);
    Ok(())
}

// A queued WM_SIZE can describe an intermediate startup size. Read the
// current client area in logical units before using it for layout or restore.
fn logical_client_size(width: i32, height: i32, dpi: u32, ui_scale: f32) -> iced::Size {
    // GetClientRect reports physical pixels. Iced applies both scale factors on resize.
    let scale = 96. / dpi as f32 / ui_scale;
    iced::Size::new(width as f32 * scale, height as f32 * scale)
}
#[test]
fn repeated_overlay_returns_preserve_logical_size() {
    for dpi in [96, 120, 144, 192] {
        for ui in [1., 1.25, 1.5, 2.] {
            let mut size = iced::Size::new(1920., 1032.);
            for _ in 0..10 {
                let factor = dpi as f32 / 96. * ui;
                size = logical_client_size(
                    (size.width * factor).round() as i32,
                    (size.height * factor).round() as i32,
                    dpi,
                    ui,
                );
            }
            assert!((size.width - 1920.).abs() < 0.51 && (size.height - 1032.).abs() < 0.51);
        }
    }
}
pub fn normal_client_size(ui_scale: f32) -> Option<iced::Size> {
    let hwnd = SHELL_HWND.load(Ordering::Relaxed) as HWND;
    if hwnd.is_null() {
        return None;
    }
    let mut rect = RECT::default();
    // SAFETY: only query the watched HWND. The APIs report invalid handles
    // on teardown, and rect is writable for the duration of the call.
    unsafe {
        if IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 || GetClientRect(hwnd, &mut rect) == 0 {
            return None;
        }
        let dpi = GetDpiForWindow(hwnd);
        if dpi == 0 || rect.right <= 0 || rect.bottom <= 0 {
            return None;
        }
        Some(logical_client_size(rect.right, rect.bottom, dpi, ui_scale))
    }
}

pub fn visible(point: iced::Point, size: iced::Size) -> bool {
    use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*};
    let rect = RECT {
        left: point.x as i32,
        top: point.y as i32,
        right: (point.x + size.width) as i32,
        bottom: (point.y + size.height) as i32,
    };
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: the initialized rectangle and correctly sized output live throughout both calls.
    unsafe {
        let monitor = MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST);
        if monitor.is_null() || GetMonitorInfoW(monitor, &mut info) == 0 {
            return false;
        }
    }
    let a = info.rcWork;
    visible_axis(
        point.x.into(),
        size.width.into(),
        a.left.into(),
        (a.right - a.left).into(),
    )
    .unwrap_or(false)
        && visible_axis(
            point.y.into(),
            size.height.into(),
            a.top.into(),
            (a.bottom - a.top).into(),
        )
        .unwrap_or(false)
}
pub fn visible_axis(x: f64, width: f64, origin: f64, extent: f64) -> Result<bool, String> {
    let end = x + width;
    let edge = origin + extent;
    Ok(!end.is_nan() && !edge.is_nan() && end.min(edge) - x.max(origin) >= 48.0)
}

use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
    Graphics::Gdi::{InvalidateRect, ScreenToClient},
    UI::{
        HiDpi::GetDpiForWindow,
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
    },
};

static SUSPENDED: AtomicBool = AtomicBool::new(false);
static MINI: AtomicBool = AtomicBool::new(false);
static BLOCK_DRAG: AtomicBool = AtomicBool::new(false);
pub fn chrome(mini: bool, blocked: bool) {
    MINI.store(mini, Ordering::Relaxed);
    BLOCK_DRAG.store(blocked, Ordering::Relaxed);
}

fn hit(x: i32, y: i32, w: i32, h: i32, mini: bool, maximized: bool) -> u32 {
    if x < 0 || x >= w || y < 0 || y >= h {
        return HTNOWHERE;
    }
    if mini {
        return if x < 56 || x >= w - 35 {
            HTCAPTION
        } else {
            HTCLIENT
        };
    }
    if !maximized {
        let left = x < 6;
        let top = y < 6;
        let right = x >= w - 6;
        let bottom = y >= h - 6;
        if top {
            return if left {
                HTTOPLEFT
            } else if right {
                HTTOPRIGHT
            } else {
                HTTOP
            };
        }
        if bottom {
            return if left {
                HTBOTTOMLEFT
            } else if right {
                HTBOTTOMRIGHT
            } else {
                HTBOTTOM
            };
        }
        if left {
            return HTLEFT;
        }
        if right {
            return HTRIGHT;
        }
    }
    if y < 40 && x < w - 160 {
        HTCAPTION
    } else {
        HTCLIENT
    }
}

unsafe extern "system" fn shell_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    _: usize,
) -> LRESULT {
    // SAFETY: Windows invokes this on the single shell's UI thread. The callback
    // owns no borrowed state. All Win32 output buffers remain live for the call.
    unsafe {
        match msg {
            WM_KEYDOWN | WM_MOUSEWHEEL | WM_MOUSEHWHEEL | WM_LBUTTONDOWN => {
                INPUT.store(true, Ordering::Relaxed)
            }
            WM_MOUSEMOVE if wp & 1 != 0 => INPUT.store(true, Ordering::Relaxed),
            WM_NCHITTEST if !BLOCK_DRAG.load(Ordering::Relaxed) => {
                let mut p = POINT {
                    x: lp as i16 as i32,
                    y: (lp >> 16) as i16 as i32,
                };
                let mut r = RECT::default();
                if ScreenToClient(hwnd, &mut p) != 0 && GetClientRect(hwnd, &mut r) != 0 {
                    let dpi = GetDpiForWindow(hwnd).max(1);
                    let logical = |v: i32| (v as f64 * 96. / dpi as f64).floor() as i32;
                    let area = hit(
                        logical(p.x),
                        logical(p.y),
                        logical(r.right),
                        logical(r.bottom),
                        MINI.load(Ordering::Relaxed),
                        IsZoomed(hwnd) != 0,
                    );
                    if area != HTNOWHERE {
                        return area as LRESULT;
                    }
                }
            }
            WM_NCLBUTTONDBLCLK if wp == HTCAPTION as usize => {
                if !MINI.load(Ordering::Relaxed) {
                    ShowWindowAsync(
                        hwnd,
                        if IsZoomed(hwnd) != 0 {
                            SW_RESTORE
                        } else {
                            SW_MAXIMIZE
                        },
                    );
                }
                return 0;
            }
            WM_POWERBROADCAST if wp == 4 => SUSPENDED.store(true, Ordering::Relaxed),
            WM_POWERBROADCAST if matches!(wp, 6 | 7 | 18) => {
                SUSPENDED.store(false, Ordering::Relaxed);
                // PBT_APMRESUMEAUTOMATIC. The compositor thread uses elapsed time.
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            WM_NCDESTROY => {
                SHELL_HWND.store(0, Ordering::Relaxed);
                RemoveWindowSubclass(hwnd, Some(shell_proc), id);
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, wp, lp)
    }
}

#[cfg(test)]
mod chrome_tests {
    use super::*;
    #[test]
    fn hit_regions_keep_controls_clickable() {
        assert_eq!(hit(200, 17, 900, 670, false, false), HTCAPTION);
        assert_eq!(hit(812, 19, 900, 670, false, false), HTCLIENT);
        assert_eq!(hit(899, 669, 900, 670, false, false), HTBOTTOMRIGHT);
        assert_eq!(hit(899, 669, 900, 670, false, true), HTCLIENT);
        assert_eq!(hit(285, 32, 368, 64, true, false), HTCLIENT);
        for x in 301..333 {
            assert_eq!(hit(x, 32, 368, 64, true, false), HTCLIENT);
        }
        assert_eq!(hit(341, 32, 368, 64, true, false), HTCAPTION);
    }
}
