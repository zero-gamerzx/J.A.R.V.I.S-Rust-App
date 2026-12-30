//! Diagnostic build only. The regular release uses the default allocator.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Counting;
#[global_allocator]
static ALLOCATOR: Counting = Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);

// SAFETY: Forward every pointer and layout unchanged to System. The counters
// perform no allocations, and failed requests leave outstanding bytes intact.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The caller guarantees a valid nonzero allocation layout.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            LIVE.fetch_add(layout.size(), Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: Same allocator and layout as the original allocation.
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: Forward the original allocation and requested size unchanged.
        let new_ptr = unsafe { System.realloc(ptr, layout, size) };
        if !new_ptr.is_null() {
            LIVE.fetch_add(size.wrapping_sub(layout.size()), Relaxed);
        }
        new_ptr
    }
}

mod probe {
    include!("../src/main.rs");
    pub fn run() -> iced::Result {
        main()
    }
}

#[cfg(windows)]
fn process_heap() -> (usize, usize) {
    use windows_sys::Win32::System::Memory::{GetProcessHeap, HEAP_SUMMARY, HeapSummary};
    let mut summary = HEAP_SUMMARY {
        cb: size_of::<HEAP_SUMMARY>() as u32,
        ..Default::default()
    };
    // SAFETY: the default process heap is valid for the lifetime of this
    // diagnostic, and the output buffer has the exact SDK layout and size.
    if unsafe { HeapSummary(GetProcessHeap(), 0, &mut summary) } == 0 {
        panic!("HeapSummary failed: {}", std::io::Error::last_os_error());
    }
    (summary.cbAllocated, summary.cbCommitted)
}

fn main() -> iced::Result {
    std::thread::spawn(|| {
        let start = std::time::Instant::now();
        eprintln!("elapsed_s,rust_live_bytes,default_heap_allocated,default_heap_committed");
        loop {
            std::thread::sleep(std::time::Duration::from_secs(2));
            #[cfg(windows)]
            let (allocated, committed) = process_heap();
            #[cfg(not(windows))]
            let (allocated, committed) = (0, 0);
            eprintln!(
                "{:.3},{},{allocated},{committed}",
                start.elapsed().as_secs_f64(),
                LIVE.load(Relaxed)
            );
        }
    });
    probe::run()
}
