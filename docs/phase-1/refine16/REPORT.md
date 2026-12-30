# Phase 1 · Refinement and revalidation · 15–16 December 2026

**Under review.** Keep Electron shipping and the Iced/wgpu probe isolated. DX12 remains provisional. Do not start Phase 2. No Electron source, user data or default launcher changes.

## What changed

- Rust main.rs and native.rs now coalesce paced ticks through UI delivery, advance past stale poses, reserve redraw storage before measurement, skip the unused frame subscription outside measured paced runs and log compositor waits and tick delivery over 20 ms separately. The Windows title exposes active view, mode, focus and message count without transcript contents.
- ui.rs and scene.wgsl adjust the compact particle footprint, core glow, metric gradients and empty send state. The transcript has a keyboard focus outline.
- Windows scripts identify the probe by PID and title prefix, test keyboard actions, verify navigation via UI Automation, capture GPU memory during stability and run isolated workload checks. examples/allocations.rs instruments the Rust allocator only in an explicit diagnostic build.

## Redraw investigation

The [previous trace](../verify15/dx12-wide-no_vsync-paced.csv) has nine intervals over two nominal 75 Hz periods. All started between 124.85 and 154.94 s. The 58.792 ms gap began at 127.567 s. Five-second resource samples around it showed no size or minimized change. They cannot resolve a 59 ms event. There was no earlier compositor or dispatch trace to attribute the stall.

A short [instrumented baseline](../look16/dx12-wide-no_vsync-paced-delays.csv) showed ticks accumulating downstream of the zero-capacity channel during startup. The [revised capture](../finalpose16/dx12-wide-no_vsync-paced-delays.csv) had two delays over 20 ms before warmup ended, down from 68. The initial long startup wait remains. This corrects a demonstrated backlog without establishing that it caused the earlier gap.

[Release measurements](comparison.txt) · [All trials](summary.txt) · [Delay log](dx12-wide-no_vsync-paced-delays.csv) · [Resources](dx12-wide-no_vsync-paced-resources.csv)

Intel UHD 630, 96 DPI, paced no_vsync, 1920×1032, nominal 75 Hz. Three seconds of warmup excluded. Both backends sampled window state. The 600-second DX12 run produced 44,983 callbacks spanning 599.98 s, 113/113 valid restored samples, 1.58% mean CPU and 58.42% mean peak 3D engine utilization. The prior run measured 1.16% and 53.9%. The DX12 p95 interval also increased from 13.73 to 13.92 ms. Neither run isolates background load.

| Workload | p95 ms | Worst ms | Within 1.1 periods |
|---|---:|---:|---:|
| DX12 600 s | 13.922 | 16.283 | 99.884% |
| Vulkan 30 s | 13.886 | 16.306 | 99.778% |
| DX12 3 × 60 s | 13.927–13.936 | 15.162 | 99.755–99.911% |
| Vulkan 3 × 60 s | 13.853–13.861 | 15.759 | 99.867–99.911% |

No post-warmup compositor or dispatch samples over 20 ms in these trials. The earlier outlier did not recur. Redraw callbacks cannot certify presented frames or physical input latency.

## Memory and stability

[Stability log](stability.txt) · [Stage breakdown](summary.txt) · [Original stability](../verify15/stability-summary.txt)

The release ran for 1,800.13 s with 354 cycles, 1,062 verified page-title transitions, 1,770 resizes, 354 minimize/restore pairs and 71 separate overlay launch/resize/exit checks. No crash. Private bytes grew 10.88 MiB from first to last cycle compared with 12.55 MiB previously. First/last 25-cycle medians rose from 112.99 to 122.66 MiB. Median handles went from 397 to 393. Across 71 GPU samples, early and late ten-sample median shared usage was 89.35 and 89.36 MiB. These counters cannot rule out growing GPU object counts. The long run had no redraw trace. The separate measured DX12 trial also grew from 75.89 to 79.38 MiB private at minute 2 versus minute 10.

[Baseline](before.csv), [DX12](dx12-memory.csv) and [Vulkan](vulkan-memory.csv) separate short idle, resize and navigation workloads. The two backend tests used the intermediate build before the final tick gate and shader tuning. First DX12 navigation raised private memory from 79.13 to 109.35 MiB. Repeated navigation, minimization and recovery ended at 110.17 MiB. Vulkan rose temporarily to 129.90 MiB during minimization and returned to 115.84 MiB. The initial jump is distinct from continued growth during long runs. It does not establish a leak.

## Visual and accessibility checks

[Compact review](compact-review.png) · [Wide review](wide-review.png) · [Keyboard output](keyboard-final.txt) · [Native edits](native.txt) · [Input measurements](keys.txt)

The top row shows Electron and Rust. Below are the half-opacity overlay and 4× absolute difference. At the five-second Rust pose, mean absolute RGB channel error fell from 5.655 to 5.524 compact and 5.494 to 5.215 wide. The compact sphere region fell from 13.01 to 11.94 and the wide metrics region from 6.85 to 4.27. DX12 captures repeated exactly at both sizes. The wide series repeated within each backend. The Electron reference has independent particle positions and timing. Typography, glass blur, ring pose, link distribution and compact header clipping still differ.

F1 exposes native keyboard help. F5 toggles focus, F6 cycles compute mode, F7 opens Terminal, F9 focuses wide transcript input and Escape returns to Dashboard. F2/F3/F4 retain their earlier functions. UIA confirmed help text and state changes. F9 plus synthetic typing and Enter produced one local message. The baseline keyboard check failed as expected. Dashboard controls still expose zero individual UIA descendants. Native F4 edits pass MSAA multilingual round trips with UIA ValuePattern unavailable. Physical screen-reader, IME, mixed monitor/DPI, theme and synchronized motion coverage remain open.

Synthetic F8 to desktop pixel p95 by run was 53.05, 50.89, 40.36 and 40.34 ms on DX12 and 15.17, 14.90, 14.99 and 39.54 ms on Vulkan. Combined p95 was 41.87 and 39.17 ms respectively. Four DX12 samples exceeded 50 ms, zero Vulkan. Two DX12 runs missed the individual p95 threshold. Physical typing, scrolling, dragging and switching remain unverified.

[Build and tests](release.txt) · [Rust Anything replay](replay.txt) · [Gate](gate.txt) · [Original fixture](../verify15/behavior/ring.ts)

Formatting, four release tests, strict Clippy and the locked build passed. The unchanged isolated ring-speed fixture passed exact replay of 12 calls and 44 fresh held-out cases on seed 378991606. Six generated inputs were outside declared types. This gate covers the calculation alone. Native Windows and GPU changes use the separate probes above.

## Allocator follow-up

[Diagnostic output](allocations.txt) · [Raw allocator samples](allocations.csv) · [Process samples](diagnostic.txt)

The separate counting allocator build ran 59 DX12 cycles in 300.72 s. Across 148 samples the first and last 25-sample medians for requested live Rust bytes were 2,179,300 and 2,201,530 bytes, a difference of 21.7 KiB. Early and late sample maxima were both about 2.21 MB. Windows private memory medians across the first and last 10 cycles rose from 114.22 to 114.65 MiB. This shorter run did not show proportional growth in live Rust requests. It excludes heap slack, native libraries, driver allocations and work bypassing the global allocator. The allocator changes timing. No root cause or leak clearance is claimed. A longer heap-stack profile separating native heap commitments, graphics allocations and allocator retention remains useful before acceptance.

## Reproduce and roll back

Use PowerShell 7.4+ from apps/desktop-rust. Keep each trial name fresh. The window scripts operate on their own test processes. The input script briefly raises the probe. Allow timed runs to finish without minimizing their windows. Do not run another GPU workload during a timed comparison.

```powershell
cargo fmt --check
cargo test --release --locked
cargo clippy --locked --release --all-targets -- -D warnings
cargo build --locked --release
./keyboard-check.ps1
powershell.exe -NoProfile -File ./accessibility.ps1
./memory-check.ps1 -Backend dx12 -Rounds 15 -OutputFile ./target/fresh-dx12.csv
./memory-check.ps1 -Backend vulkan -Rounds 15 -OutputFile ./target/fresh-vulkan.csv
./benchmark.ps1 -Paced -Wide -Mode no_vsync -Seconds 600 -Trial fresh16 -Backends dx12 -Resources
./benchmark.ps1 -Paced -Wide -Mode no_vsync -Seconds 30 -Trial fresh16 -Backends vulkan -Resources
./benchmark.ps1 -Paced -Compact -Mode no_vsync -Seconds 3 -Trial fresh16
foreach ($i in 1..3) {
  ./benchmark.ps1 -Paced -Wide -Mode no_vsync -Seconds 60 -Trial "fresh16-$i" -Resources
}
./input.ps1 -Paced -Mode no_vsync -Trial fresh16
python ../../docs/phase-1/compare.py --trial fresh16
./window-check.ps1 -DurationSeconds 1800
foreach ($i in 1..3) { ./input.ps1 -Paced -Mode no_vsync -Trial "fresh16-keys-$i" }
cargo build --release --locked --example allocations
./window-check.ps1 -DurationSeconds 300 -AllocationLog ./target/fresh-alloc.csv
```

Run summary.py, keys.py and allocations.py here to recompute the saved results. Rust Anything commands are in the [previous handoff](../verify15/HANDOFF.md). No caller was switched. To roll back the preview, close the test instance and run Electron normally. The earlier local release binary was preserved under apps/desktop-rust/target/release/baseline16.exe. The original running preview was restored. Keep Phase 1 open and await explicit approval.
