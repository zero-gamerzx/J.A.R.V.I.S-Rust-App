use std::time::{Duration, Instant};
use windows::{
    core::Interface,
    Win32::{
        Foundation::HMODULE,
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_HARDWARE,
            Direct3D11::*,
            Dxgi::{Common::*, *},
        },
    },
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsIconic};
fn main() -> windows::core::Result<()> {
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();
    let [id, x, y, w, h, seconds] = args[..] else {
        panic!("hwnd x y width height seconds")
    };
    let hwnd = id as *mut _;
    // SAFETY: use one D3D device on this thread. Only the selected client
    // rectangle is copied to CPU memory. No frame or pixel values are stored.
    unsafe {
        let (mut dev, mut ctx) = (None, None);
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_FLAG::default(),
            None,
            D3D11_SDK_VERSION,
            Some(&mut dev),
            None,
            Some(&mut ctx),
        )?;
        let dev = dev.unwrap();
        let ctx = ctx.unwrap();
        let dx: IDXGIDevice = dev.cast()?;
        let out: IDXGIOutput1 = dx.GetAdapter()?.EnumOutputs(0)?.cast()?;
        let bounds = out.GetDesc()?.DesktopCoordinates;
        assert_eq!((bounds.left, bounds.top), (0, 0));
        assert!(x + w <= bounds.right as usize && y + h <= bounds.bottom as usize && w * h > 0);
        let dup = out.DuplicateOutput(&dev)?;
        let mut tex = None;
        dev.CreateTexture2D(
            &D3D11_TEXTURE2D_DESC {
                Width: w as u32,
                Height: h as u32,
                MipLevels: 1,
                ArraySize: 1,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                ..Default::default()
            },
            None,
            Some(&mut tex),
        )?;
        let tex = tex.unwrap();
        let area = D3D11_BOX {
            left: x as u32,
            top: y as u32,
            right: (x + w) as u32,
            bottom: (y + h) as u32,
            front: 0,
            back: 1,
        };
        let dirty_only = std::env::var_os("DIRTY_ONLY").is_some();
        let mut rects = vec![windows::Win32::Foundation::RECT::default(); 4096];
        let start = Instant::now();
        let mut last = vec![0u32; w * h];
        // Keep stdout and CSV formatting out of the acquired frame interval.
        let mut observations = Vec::with_capacity(seconds.saturating_mul(120));

        while start.elapsed() < Duration::from_secs(seconds as u64) {
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut surface = None;
            if let Err(e) = dup.AcquireNextFrame(100, &mut info, &mut surface) {
                if e.code() == DXGI_ERROR_WAIT_TIMEOUT {
                    continue;
                }
                return Err(e);
            }
            if info.LastPresentTime != 0 {
                assert!(
                    GetForegroundWindow() == hwnd && IsIconic(hwnd) == 0,
                    "pilot lost foreground"
                );
                if dirty_only {
                    let mut bytes = 0;
                    let unit = std::mem::size_of_val(&rects[0]);
                    dup.GetFrameDirtyRects(
                        (unit * rects.len()) as u32,
                        rects.as_mut_ptr(),
                        &mut bytes,
                    )?;
                    let changed = rects[..bytes as usize / unit].iter().any(|r| {
                        r.left < (x + w) as i32
                            && r.right > x as i32
                            && r.top < (y + h) as i32
                            && r.bottom > y as i32
                    });
                    observations.push((
                        info.LastPresentTime,
                        usize::from(changed),
                        info.AccumulatedFrames,
                    ));
                    dup.ReleaseFrame()?;
                    continue;
                }
                let frame: ID3D11Texture2D = surface.unwrap().cast()?;
                ctx.CopySubresourceRegion(&tex, 0, 0, 0, 0, &frame, 0, Some(&area));
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                ctx.Map(&tex, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
                let mut changed = 0;
                for row in 0..h {
                    let data = std::slice::from_raw_parts(
                        mapped
                            .pData
                            .byte_add(row * mapped.RowPitch as usize)
                            .cast::<u32>(),
                        w,
                    );
                    for (prev, &cur) in last[row * w..(row + 1) * w].iter_mut().zip(data) {
                        changed += usize::from(*prev != cur);
                        *prev = cur;
                    }
                }
                ctx.Unmap(&tex, 0);
                observations.push((info.LastPresentTime, changed, info.AccumulatedFrames));
            }
            dup.ReleaseFrame()?;
        }
        println!("qpc,changed,accumulated");
        for (tick, changed, accumulated) in observations {
            println!("{tick},{changed},{accumulated}");
        }
    }
    Ok(())
}
