//! Windows-only allocation size histogram. Records sizes, never heap contents.
//! Run separately from frame timing because snapshots briefly lock the heap.
#[cfg(windows)]
mod probe {
    include!("../src/main.rs");
    pub fn run() -> iced::Result {
        main()
    }
}

#[cfg(windows)]
fn histogram() -> Vec<u32> {
    use windows_sys::Win32::System::Memory::*;
    const BUSY: u16 = 4; // PROCESS_HEAP_ENTRY_BUSY in minwinbase.h
    let mut counts = vec![0u32; 65536];
    let mut entry = PROCESS_HEAP_ENTRY::default();
    // SAFETY: the process owns the default heap. Perform no allocation,
    // logging or callback while locked. HeapWalk fills the same entry on
    // each iteration. We inspect only the block metadata.
    unsafe {
        let heap = GetProcessHeap();
        assert_ne!(HeapLock(heap), 0);
        while HeapWalk(heap, &mut entry) != 0 {
            if entry.wFlags & BUSY != 0
                && let Some(n) = counts.get_mut(entry.cbData as usize)
            {
                *n = n.saturating_add(1);
            }
        }
        let status = windows_sys::Win32::Foundation::GetLastError();
        assert_ne!(HeapUnlock(heap), 0);
        assert_eq!(status, windows_sys::Win32::Foundation::ERROR_NO_MORE_ITEMS);
    }
    counts
}

#[cfg(windows)]
fn main() -> iced::Result {
    use std::io::Write;
    if std::env::args().any(|s| s == "--offscreen") {
        offscreen();
        return Ok(());
    }
    std::thread::spawn(|| {
        let start = std::time::Instant::now();
        let mut log = std::io::BufWriter::new(std::io::stderr());
        writeln!(log, "elapsed_s,bytes,count").unwrap();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(8));
            let counts = histogram();
            let t = start.elapsed().as_secs_f64();
            for (size, count) in counts.into_iter().enumerate() {
                if count != 0 {
                    writeln!(log, "{t:.2},{size},{count}").unwrap();
                }
            }
            log.flush().unwrap();
        }
    });
    if std::env::args().any(|s| s == "--blank") {
        let result = iced::application::<_, _, iced::Theme, iced::Renderer>(
            || 0u32,
            |n: &mut u32, _: std::time::Instant| *n += 1,
            |_: &u32| iced::widget::space(),
        )
        .title("JARVIS Desktop | Blank")
        .subscription(|_| iced::window::frames())
        .run();
        // The event loop has returned. Sample before the process exits to
        // distinguish deferred destruction from persistent heap allocations.
        for delay in [0, 1, 4] {
            std::thread::sleep(std::time::Duration::from_secs(delay));
            println!(
                "post-close +{delay}s: {} blocks of 87 bytes",
                histogram()[87]
            );
        }
        return result;
    }
    probe::run()
}
#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn offscreen() {
    use iced::wgpu as gpu;
    iced::futures::executor::block_on(async {
        let instance = gpu::Instance::new(&gpu::InstanceDescriptor {
            backends: gpu::Backends::DX12,
            ..Default::default()
        });
        let adapter = instance.request_adapter(&Default::default()).await.unwrap();
        let (device, queue) = adapter.request_device(&Default::default()).await.unwrap();
        let buffer = device.create_buffer(&gpu::BufferDescriptor {
            label: None,
            size: 8192,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        for writes in [0, 1, 2, 4] {
            let start = histogram();
            for _ in 0..300 {
                for _ in 0..writes {
                    queue.write_buffer(&buffer, 0, &[0; 128]);
                }
                let encoder = device.create_command_encoder(&Default::default());
                queue.submit([encoder.finish()]);
                device.poll(gpu::PollType::wait_indefinitely()).unwrap();
            }
            let end = histogram();
            println!(
                "300 submits, {writes} writes each, 87-byte count {} to {}",
                start[87], end[87]
            );
        }
        let mut belt = gpu::util::StagingBelt::new(4336);
        for batch in 0..3 {
            let start = histogram();
            for _ in 0..300 {
                let mut encoder = device.create_command_encoder(&Default::default());
                belt.write_buffer(
                    &mut encoder,
                    &buffer,
                    0,
                    gpu::BufferSize::new(4336).unwrap(),
                    &device,
                )
                .fill(0);
                belt.finish();
                queue.submit([encoder.finish()]);
                belt.recall();
                device.poll(gpu::PollType::wait_indefinitely()).unwrap();
            }
            let end = histogram();
            println!(
                "300 recycled uploads, 87-byte count {} to {}",
                start[87], end[87]
            );
            if batch > 0 {
                assert!(end[87] <= start[87] + 2, "steady-state upload growth");
            }
        }
    });
}
