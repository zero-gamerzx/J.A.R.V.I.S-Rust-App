# Vulkan resize investigation · corrected measurement

**Result on Intel UHD 630** — The apparent unbounded growth came from using the Windows GPUProcessMemory SharedUsage performance counter as a measure of live allocations. The same process can release every Vulkan object and retain a high reading on this counter. Kernel segment commitments and budget usage remained bounded. The investigation does not establish which Windows or driver component produced the stale value.

## Isolation

1. The [earlier blank Iced control](vulkan-resize.md) reproduced the symptom without the dashboard. The experimental dependency changes were discarded.
2. The [direct Win32 Vulkan probe](../../../apps/desktop-rust/pilot/vk-probe/src/main.rs) uses neither Iced nor wgpu. It repeats four sizes, waits for idle and destroys the swapchain at each size. Both [creation alone](dxgi13/create.csv) and [clear and present](dxgi13/present.csv) returned to exactly the same DXGI current usage on each of seven cycles, respectively 8,556,544 and 8,593,408 bytes. Both returned to zero after device destruction. The corresponding Windows performance samples still showed [152.31 MB](dxgi13/create-gpu.csv) and [152.40 MB](dxgi13/present-gpu.csv) around teardown.
3. The [external sampler](../../../apps/desktop-rust/pilot/vk-probe/src/bin/gpu-usage.rs) queries WDDM process segment BytesCommitted and local plus nonlocal budget Usage via D3DKMTQueryStatistics. It uses a query-only process handle. The [harness](../../../apps/desktop-rust/pilot/gpu-commit.ps1) checks the process and adapter LUID and rejects missing, zero or incompatible readings. It targets a single physical adapter. Both measures retain the original 512 MiB growth limit. The legacy counter remains in every CSV. [Boundary tests](../../../apps/desktop-rust/pilot/gpu-commit-test.ps1) cover both fields and missing samples.

## Unmodified revision 11 pilot

The [30-minute series](../../phase-5/kernel13-vulkan/stability.csv) contains 345 cycles over 1,803.808 seconds, 1,380 resizes, 345 restores, 69 overlays, 621 rapid route events and 69 terminal bursts. [Summary](kernel13.txt) · [Analysis](kernel13.py) · [Events](../../phase-5/kernel13-vulkan/events.txt)

| Bytes | First | Last | Peak |
| --- | ---: | ---: | ---: |
| Kernel committed | 98,693,120 | 98,852,864 | 98,861,056 |
| Kernel budget usage | 98,693,120 | 98,852,864 | 98,861,056 |
| Legacy shared counter | 215,396,352 | 29,310,652,416 | 29,310,652,416 |

The peak increase in live GPU commitments was 164 KiB. Handles went from 407 to 400. Private bytes fluctuated between 108.88 and 122.38 MB. These data support bounded GPU allocation for this workload. They cannot exclude unrelated leaks on other systems.

## Fresh 75 Hz mixed trials

| Backend | Three 60-second callback budget rates | Maximum gap | Reversed or repeated shader times |
| --- | --- | ---: | ---: |
| [DX12](dual13dx.txt) | 99.712%, 99.778%, 99.756% | 26.002 ms | [0](animation13dx.txt) |
| [Vulkan](dual13vk.txt) | 99.889%, 99.867%, 99.934% | 25.770 ms | [0](animation13vk.txt) |

All six 1920 × 1032 runs met the 14.67 ms application callback target. These traces cannot measure physical presentation or input-to-visible latency. Only one display and one machine were available. Kernel trace access was denied in this session.

## Reproduction

From apps/desktop-rust with fresh trial names, run serially. The diagnostic crate has an independent lockfile. The shipping dependency graph and launcher are unchanged.

~~~powershell
cargo build --offline --locked --manifest-path pilot/vk-probe/Cargo.toml --target-dir target/vkprobe
./pilot/direct-vk.ps1 -Trial direct-fresh
./pilot/gpu-commit-test.ps1
./shell-check.ps1 -BuildDir target/pilot11/pilot-11 -Executable JarvisPilot.exe -Regression -Hud -Trial vk-fresh -Backend vulkan -DurationSeconds 1800
~~~
