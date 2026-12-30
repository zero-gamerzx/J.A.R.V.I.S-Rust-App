# Phase 2 · Native shell review

16 December 2026 · Windows preview · Phase 2 approved. [Phase 3 evidence](../phase-3/README.md)

[Shell captures](final/review.png) · [Scale matrix](matrix/review.png) · [Window checks on DX12](native-dx12.txt) · [Vulkan](native-vulkan.txt) · [Timing](timing.txt) · [Rust Anything gate](behavior/gate.txt)

## Run and roll back

From apps/desktop-rust in PowerShell 7.4+ run the following commands.

```powershell
cargo build --locked --release
./shell.ps1
# Comparison
./shell.ps1 -Backend vulkan
```

The launcher runs jarvis-probe.exe --shell with paced Iced/wgpu. The default backend is DX12. To roll back, close the preview and run Electron normally. No application switch, Electron edits or Electron profile access. The preview stores only position, normal size and maximize state in %LOCALAPPDATA%/JarvisRustPreview/shell.bounds. Loading happens before the event loop. Saving happens after it exits. The Phase 1 probe still runs without --shell.

| Control | Action |
| --- | --- |
| F1 | Keyboard help |
| F2 or dashboard camera | Establish Uplink dialog. Tab or arrows move focus. Enter or Escape closes it. |
| F3 | Cycle JARVIS Matrix, Sarvam AI and Midnight Frost accents |
| F5 / F9 | Dashboard focus mode / wide transcript focus |
| F6 or Ctrl+Tab | Next tab. Shift reverses direction. |
| F10 | Toggle the 368×64 mini overlay. Escape or the expand icon returns. |
| F11 | Enter or leave fullscreen. Leave fullscreen before entering mini mode. |
| F12 | Toggle always-on-top on the main shell |

The ten navigation routes follow the Electron order. Dashboard and Terminal retain their approved prototype content. Other routes expose labeled shells until their feature phases. The three accent presets affect the shell, while the existing dashboard keeps its Phase 1 colors. Segoe UI, Consolas and local Remix SVG icons are used. No new microphone, network, camera, screen sharing or power actions. The Electron main process currently reports overlay mode false. F10 makes the renderer's dormant mini design reviewable in Rust.

## Behavior and interaction evidence

[Seven release tests](final-tests.txt) and [strict all-target Clippy](final-lint.txt) passed. The [fixture](behavior/visible.ts) isolates one axis of Electron's 48-pixel window visibility condition. The same calculation lives in native.rs and the [N-API test port](behavior/rust/visible-rs/src/port.rs). Exact replay passed nine synthetic calls including negative positions and boundary overlaps, then 50 fresh and 36 perturbed cases on seed 846615663. A disposable strict-greater-than substitution [failed three cases](behavior/negative.txt), exit 1. The gate covers this calculation only. No caller switch.

Window tests exercised all ten tab names, the dialog, keyboard help, themes, fullscreen, pinning, overlay return, minimize, maximize, restore and reopening at 1280×800. The frame counters in [DX12](native-dx12/first.log) and [Vulkan](native-vulkan/first.log) stayed constant on the Chat placeholder, in the overlay, while minimized and during simulated suspension. They advanced after restore and simulated resume. These counters track animation messages. The capture mode deliberately keeps a clock for the fixed pose and timed export.

Live pointer testing on the Rust window found and corrected an issue with dragging. Native hit testing now separates controls, title and resize edges. The client origin moved from (510,205) to (590,255) on an 80×50 drag. The overlay moved to (516,243). Clicking Expand returned the dashboard to (590,255). A live title double-click maximized the earlier build. [Posted mouse messages](native-pointer.txt) passed navigation, source selection and window controls but did not expand the overlay. Live input and F10/Escape both worked. Keep this synthetic test discrepancy visible.

[Controlled loss](recovery-dx12/attempt-1.stderr) destroyed only the diagnostic application's logical DX12 device. A fatal lost-device message triggered one restart on the same backend. [The new process rendered successfully](recovery-dx12/recovered.png). This is launcher-level recovery. Unsaved preview state can be lost. A real system-wide driver reset and physical sleep were not performed. Suspend/resume notifications were posted only to the test window.

## Visual checks

One 1920×1080 display at 96 DPI, 1920×1032 work area, Intel UHD 630. The [matrix](matrix.txt) checks wide, compact, 400×620 minimum and overlay at 100%, 125%, 150% and 200% application scaling. All 16 image sizes matched. The first 200% capture lost side panels through double scaling. The correction preserves the wide layout. The compact scroll rail was hidden while retaining tab scrolling. [Header mean absolute RGB error](visual.txt) against Phase 0 is 9.41 compact, 10.24 wide and 14.56 minimum. Compare [compact](final/compact-overlay.png), [wide](final/wide-overlay.png) and [minimum](final/minimum-overlay.png) overlays. The shot matrix uses a fixed Rust pose. Variance remains in title lettering, tab geometry, icons, panel blur and independently timed particles. Mixed physical DPI and moving between monitors remain unverified. No pixel-parity claim.

## Redraw timing

Six 60-second wide runs with three seconds of warmup, nominal 75 Hz, no_vsync plus compositor pacing. All completed traces had valid restored dimensions. [Per-trial measurements](timing.txt) are separate from the visual comparisons.

| Backend | p95 interval | Worst gap | Within 1.1 periods by run |
| --- | ---: | ---: | --- |
| DX12 | 14.13–14.17 ms | 18.59 ms | 98.777%, 99.266%, 99.133% |
| Vulkan | 13.86–14.16 ms | 15.74 ms | 99.244%, 98.777%, 99.978% |

No interval exceeded 50 ms. Two trials fell below the proposed 99% threshold. Physical presentation, input-to-photon latency and cause attribution require separate instrumentation. A startup lookup failure was retained in timing-incomplete. A minimized Vulkan attempt in timing-3 timed out and was replaced by timing-3-vulkan. The early long-dx12 stress attempt observed topmost false after the test repeatedly pushed the window to the bottom. The revised harness preserves z-order during resizing and still asserts topmost.
## Endurance

The [DX12 run](soak/stability.csv) completed 402 cycles in 1,801.188 seconds. [Event checks](stability.txt) confirmed 402 tab changes, dashboard returns and restores each, 1,608 resizes and 81 overlay round trips. No crash or assertion failure occurred on this rerun.

Private memory grew from 80.79 to 92.08 MiB (+11.29). The first and last 25-cycle medians were 82.63 and 91.81 MiB. Shared GPU memory rose from 59.77 to 61.43 MiB and handles fell from 394 to 387. The private memory trend remains unresolved. These process counters do not distinguish retained allocations from allocator caching. This resizing workload differs from the Phase 1 animation test.

## Files and reproduction

Under apps/desktop-rust the entry and lifecycle are in src/main.rs, navigation in src/shell.rs, chrome in src/ui.rs, Windows hit testing in src/native.rs and diagnostic device loss in src/scene.rs. Cargo.toml enables the Windows APIs and diagnostic feature. Local icons, the shell launcher and scripts below accompany changes to probe-window.ps1 and window-check.ps1. The migration plan and Phase 1 handoff link here.

Use fresh trial names for new runs. These window checks assume the display geometry above. Keep the test window visible.

```powershell
cargo fmt --check
cargo test --release --locked
cargo clippy --locked --release --all-targets --all-features -- -D warnings
cargo build --release --locked
./shell-check.ps1 -Trial fresh-dx12 -Backend dx12
./shell-check.ps1 -Trial fresh-vulkan -Backend vulkan
./shell-check.ps1 -Trial fresh-long -DurationSeconds 1800
./shell-capture.ps1 -Trial fresh-captures
python ../../docs/phase-2/compare.py fresh-captures
./shell-capture.ps1 -Trial fresh-matrix -Cases compact,wide,minimum,overlay,minimum125,minimum150,minimum200,overlay125,overlay150,overlay200,compact125,compact150,compact200
foreach ($i in 1..3) {
    ./benchmark.ps1 -Shell -Paced -Wide -Resources -Mode no_vsync -Seconds 60 -Trial "fresh-timing-$i"
}
# Known synthetic failure at overlay expansion
./shell-pointer.ps1 -Trial fresh-pointer
```

From docs/phase-2 run `python matrix.py`, `python timing.py` and `python stability.py` to check the saved evidence. Image comparisons require Pillow and NumPy.

For controlled recovery use an isolated checkout with the recovery-dx12 output directory absent. Build with `cargo build --release --locked --features device-loss-test`, copy target/release/jarvis-probe.exe to target/release/device-test.exe, rebuild without the feature and run `./shell.ps1 -RecoveryTest`.

Rust Anything used local revision c0f1d52f3e375e5676adbfe7e00ad9a233e22388. From the project root use the following in a fresh fixture directory to avoid replacing the reviewed recordings.

```powershell
$ra="$PWD/.data/rust-anything/target/debug/rust-anything.exe"
$fixture="$PWD/docs/phase-2/behavior"
$scratch=New-Item -ItemType Directory -Path ".data/phase2-$([guid]::NewGuid())"
Copy-Item "$fixture/visible.ts","$fixture/inputs.jsonl" $scratch.FullName
Set-Location $scratch.FullName
& $ra doctor
& $ra analyze .
& $ra bridge . visible.ts --kind napi
& $ra record rust/visible-rs --count 0 --inputs inputs.jsonl
Copy-Item "$fixture/rust/visible-rs/src/port.rs" rust/visible-rs/src/port.rs
& $ra build rust/visible-rs
& $ra diff rust/visible-rs
& $ra gate rust/visible-rs --held-out-seed 846615663
```
