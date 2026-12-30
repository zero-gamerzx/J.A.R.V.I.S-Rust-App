# Phase 3 · Native dashboard review

16 December 2026 · Windows Rust preview · [Phase 4A review](../phase-4a/README.md)

[Interactive comparison and transition player](review.html) · [Dashboard](dashboard.jpg) · [States](states.jpg) · [Widgets](widgets.jpg) · [Layers](layers.jpg) · [Timings](timing.txt)

**Approved with open findings.** The 30-minute window test completed. Private memory grew 23.28 MiB. One DX12 callback gap reached 536.68 ms. Both remain unexplained. The visual reference is close in several views and visibly different in others.

## Launch and rollback

Run in PowerShell 7.4+ from apps/desktop-rust.

```powershell
cargo build --release --locked
./shell.ps1
# or
./shell.ps1 -Backend vulkan
```

The native preview is opt-in. Close it and run Electron normally to roll back. The Electron project, user profiles, services and live credentials are outside this change. The preview retains its separate Phase 2 bounds file. Test profiles use temporary bounds or isolated folders. No calls are made to weather, finance, mail, image generation, map tile or tunnel services.

| Dashboard input | Result |
| --- | --- |
| F4 / Shift+F4 | Step forward / backward through the eleven visual states |
| F5 / Escape | Focus the core / leave focus |
| Drag across the sphere | Orbit with damped pitch and yaw |
| F7 / Shift+F7 | Step through the offline widgets, details and closed state |
| Enter on mail or map | Toggle the message body or route |
| Escape or Close | Dismiss the widget |
| F6 / F10 | Switch view / toggle mini overlay after closing a widget |

The window title exposes the current state and fixture number. Fixtures 1–6 show weather, stock, inbox, image loading, wormhole and map. Fixtures 7–9 show the email body, image error and sample route. The QR encodes the reserved example.invalid fixture. The stock chart uses 100, 97, 103 and 105. Map tiles stay black as in the offline reference. The route is synthetic. Offline controls do not initiate external operations.

## Implementation boundary

The dashboard mounts Sphere, which delegates to HolographicCoreScene. The memory state uses its torus. The standalone ArcReactor component has no active mount in the Electron renderer. Wormhole is an event-driven QR panel. The native preview uses keyboard and environment fixtures in place of a live event bridge.

- [State and audio](../../apps/desktop-rust/src/hud.rs) and [heartbeat](../../apps/desktop-rust/src/beat.rs) implement canonical states, aliases, nested detail decoding, tool classification, legacy flags, precedence, clamped exponential transitions, audio bands, fallback cadence, rotation, 450 ms transition pulse and pitch limits. HUD_STATE, HUD_TOOL, HUD_VOICE, HUD_FLAGS and HUD_AUDIO allow startup fixtures.
- [Network](../../apps/desktop-rust/src/network.rs), [pipeline](../../apps/desktop-rust/src/scene.rs) and [shader](../../apps/desktop-rust/src/scene.wgsl) retain 2,600 sphere points, three independently rounded network populations, distance-qualified links, parallax, sparks, scanner and additive rings and particles. The camera uses 58° and z = 5.1. Procedural glow is evaluated analytically. The GPU uses the full window render target.
- [Dashboard and widgets](../../apps/desktop-rust/src/ui.rs), [entry and controls](../../apps/desktop-rust/src/main.rs), [QR fixture](../../apps/desktop-rust/icons/FixtureQR.svg), Cargo.toml and Cargo.lock implement the preview. The lockfile selects the cached Tokio 1.54.1 in place of 1.54.2 during offline dependency resolution.
- The renderer uses seeded motion, analytic glow and sampled ring geometry. Browser backdrop blur, text, depth, tone mapping, random positions, shadows and widget styling differ. Lifecycle coverage uses Rust state tests and repeated window transitions. It does not reproduce DOM event subscriptions, Three.js texture allocation or a live audio feed.

## Behavior evidence

[Release tests](final-tests.txt) and [strict Clippy](final-lint.txt) cover the native paths. [Rust Anything](behavior/gate.txt) covers the heartbeat isolated from state-machine.ts. The original nine recordings replayed exactly. An initial [source scan](behavior/include-failure.txt) rejected an include outside the bridge crate. The local bridge now contains a byte-identical copy. The [exact gate](behavior/exact.txt) found three tiny floating-point differences in held-out calls. Re-recording with an explicit 1e-15 tolerance passed 9 recorded, 15 fresh and 7 perturbed cases on seed 846615663. [Diff](behavior/diff.txt) reports zero recorded calls needing the tolerance. No caller switch. The gate gives no visual or performance guarantee.

To replay with the pinned clone from the repository root, run the following. Run record only in a fresh copy when intentionally refreshing evidence.

```powershell
$ra="$PWD/.data/rust-anything/target/debug/rust-anything.exe"
Set-Location docs/phase-3/behavior
# Original extraction and recording commands for a fresh directory containing beat.ts and inputs.jsonl
# & $ra doctor
# & $ra analyze .
# & $ra bridge . beat.ts --kind napi
# & $ra record rust/beat-rs --count 0 --inputs inputs.jsonl --float-tolerance 1e-15
# Restore the reviewed port.rs and beat.rs before building a fresh bridge.
if((Get-FileHash ../../../apps/desktop-rust/src/beat.rs).Hash -ne (Get-FileHash rust/beat-rs/src/beat.rs).Hash){throw "Heartbeat source mismatch"}
& $ra build rust/beat-rs
& $ra diff rust/beat-rs
& $ra gate rust/beat-rs --held-out-seed 846615663
```

[State and tool replay](state/gate.txt) covers the two string adapters in [state.ts](state/state.ts). Unknown state names map to an empty string at this bridge boundary. The initial [held-out failure](state/unicode-failure.txt) exposed a difference in word classes for ésearch. The port now uses the original ASCII separators after lowercasing. The bridge also flagged an included source file for containing recorded state names. The full functions now live directly in port.rs for inspection. [Source check](state/check.py) compares them against hud.rs. The exact gate passed 152 recorded, 96 fresh and 100 perturbed calls. No comparison tolerance for these functions.

Run the same Rust Anything sequence from state using state.ts and rust/state-rs, omitting the float tolerance. Run `python check.py` there to verify native source parity.

## Reproducing the validation

Use new trial names in a populated checkout. From apps/desktop-rust run these commands separately, leaving the test windows visible on a 1920×1080 display with a 1920×1032 work area at 96 DPI. The analysis scripts read the saved trial names. Python requires NumPy and Pillow.

```powershell
cargo fmt --check
cargo test --locked --release
cargo clippy --locked --release --all-targets --all-features -- -D warnings
cargo build --locked --release
./shell-check.ps1 -Hud -Trial soak -DurationSeconds 1800
./hud-capture.ps1 -Trial final
foreach($backend in 'dx12','vulkan'){
  ./shell-check.ps1 -Hud -Trial "window-$backend" -Backend $backend
  ./hud-input.ps1 -Trial "input-$backend" -Backend $backend
}
foreach($run in 1..3){
  ./benchmark.ps1 -Hud -Shell -Paced -Wide -Resources -Mode no_vsync -Seconds 60 -Trial "timing-$run"
}
Set-Location ../../docs/phase-3
python visual.py
python timing.py
python stability.py
```

## Endurance and input

[DX12 cycles](soak/stability.csv) · [Window and state events](soak/events.txt) · [Count and memory checks](stability.txt) · [DX12 input](input-dx12/input.csv) · [Vulkan input](input-vulkan/input.csv)

The 1,802.34-second run completed 365 state changes, 365 view round trips, 1,460 resizes, 365 minimize/restore pairs and 73 overlay round trips. No crash or failed window assertion. Private memory rose from 79.34 to 102.63 MiB (+23.28). First and last 25-cycle medians were 81.38 and 101.81 MiB. Handles fell from 394 to 387. Shared GPU bytes rose from 59.06 to 61.53 MiB and then held steady. These counters cannot rule out accumulation inside an allocation pool. Growth is unresolved. Phase 2 recorded +11.29 MiB under a different workload.

The [endurance build](soak/binary.sha256) predates the last widget styling and controls, viewport sizing adjustment, Unicode tool fix and diagnostic recording. [Final build](final.sha256) verification is separate. Release tests and diagnostic compilation ran alongside parts of the soak. No simultaneous GPU benchmark.

Twenty repetitions per action and backend. The script posts messages only to the local preview. Times end on a header or weather pixel change sampled from the desktop, or a client width change for the mini overlay. These are software proxies. They exclude physical input and display latency. No typing, dragging or scrolling latency claim.

| p95 in ms | DX12 | Vulkan |
| --- | ---: | ---: |
| Dashboard → Task Manager | 38.62 | 14.96 |
| Dashboard return | 15.07 | 14.49 |
| Show weather | 40.75 | 15.20 |
| Close weather | 40.54 | 15.16 |
| Mini width | 17.96 | 12.11 |
| Restore width | 13.08 | 16.21 |

One DX12 tab change reached 51.29 ms. All measured p95 values were under 50 ms.

## Visual and motion comparisons

[Fixed pose results](visual.txt) · [Interrupted transition](transition.jpg) · [Thinking samples](motion.jpg) · [Message and route](detail.jpg)

- All eleven states produced distinct images. Repeating the fixed idle pose produced identical RGB pixels. The isolated network, point cloud, scanner rings and glow were inspected separately. Layer isolation enables color. The normal inactive composite uses the grayscale treatment from dashboard.tsx. Electron references are composites, so isolated layers have no independent Electron pixel baseline.
- The dashboard, minimum and focus comparisons had mean absolute RGB differences of 5.83, 9.36 and 6.23 on the 0–255 scale. Minimum keeps the scrollable Phase 2 tabs where the reference shows status and time. Focus has dimmer particles and a different exit control. Phase 0 measured a 329×334 settled core at minimum. The final shader uses the viewport-based scale instead of shrinking the core to 38% of window width.
- Widget differences ranged from 2.30 for inbox to 13.62 for wormhole. The stock chart, loading spinner and error view were revised after the first capture. Weather still differs in the sun and details. Wormhole has a smaller QR, different spacing and offline wording. There is no live tunnel. Route and message detail lack equivalent captured Phase 0 views.
- [Sequence timestamps](final/sequence.csv) cover 29 samples across 1.494 seconds. The diagnostic starts a listening transition after 200 ms and interrupts it with thinking after 425 ms. The player uses request times. The three fixed Thinking poses use 0, 225 and 450 ms. Phase 0 samples had different clocks and seeds. These are qualitative comparisons. They cannot establish frame-for-frame or display parity.

## GPU timing

Intel UHD 630, 1920×1032, nominal 75 Hz, three 60-second release runs per backend after three seconds of warmup. The paced shell uses no_vsync. Measurements are redraw callbacks. Captures run separately and the benchmark screenshot is taken after the trace.

| Backend | p95 intervals in ms | Maximum gaps in ms | Within 1.1 periods |
| --- | --- | --- | --- |
| DX12 | 13.850 / 13.773 / 13.802 | 536.682 / 14.863 / 14.865 | 99.615% / 99.956% / 99.978% |
| Vulkan | 13.825 / 13.857 / 13.831 | 14.690 / 16.261 / 14.726 | 99.978% / 99.778% / 99.978% |

All six callback samples met 99% within 14.67 ms. [DX12 trial 1](timing-1/dx12-wide-no_vsync-paced.csv) had a long interval starting around 4.814 seconds, followed by bursts as high as 171 callbacks in a second. Its 77.91 Hz average cannot represent display throughput. The [stage log](timing-1/dx12-wide-no_vsync-paced-delays.csv) has no matching long compositor wait or tick delivery delay during that interval. Five-second resource samples do not exclude a short window-state change. The no-stall target remains unverified.

[Resource means](timing.txt) cover eleven samples per trial. DX12 averaged 1.43–1.93% process CPU, 63.55–68.00% 3D utilization and 96.27–96.97 MiB working set. Vulkan averaged 1.37–1.43%, 72.18–72.64% and 159.50–159.92 MiB. [Electron reference](../phase-0/README.md) reported summed CPU of 20.59–20.71%, GPU of 75.71–76.71% and summed working sets of 550–585 MiB. Electron used multiple processes, a different sampling method and more features. A direct speedup or idle power comparison is unsupported.

## Follow-up checks

[DX12](window-dx12/events.txt) passed the full window sequence. The [first Vulkan run](window-vulkan/events.txt) returned from mini mode with the dashboard title but a 160×28 client area instead of 1280×800. The saved normal bounds were correct. The original trace did not log minimized state at that point. After adding an explicit IsIconic check to the verification script, the [Vulkan retest](vulkan-retest/events.txt) passed. The underlying cause of the first failure is unknown. Keep this risk open.

The [additional DX12 run](timing-check.txt) recorded 4,497 intervals, 13.86 ms p95, 18.08 ms maximum and 99.956% within 1.1 periods. All 1,778 [window samples](timing-check/dx12-wide-no_vsync-paced-window.csv) between 3 and 63 seconds after launch reported 1920×1032 and no minimization. The longest sampling gap was 398 ms including resource collection. The first trial's long redraw gap did not recur. This retest does not explain or replace trial 1.

```powershell
# From apps/desktop-rust, use fresh trial names for repeats
./shell-check.ps1 -Hud -Trial vulkan-retest -Backend vulkan
./benchmark.ps1 -Hud -WatchWindow -Shell -Paced -Wide -Resources -Mode no_vsync -Backends dx12 -Seconds 60 -Trial timing-check
cargo build --example allocations --locked --release
./shell-check.ps1 -Hud -Allocator -DurationSeconds 120 -Trial allocator
python ../../docs/phase-3/diagnostics.py
```

[Counting allocator results](diagnostics.txt) · [Live Rust requests](allocator/reopen.stderr) · [Private memory samples](allocator/stability.csv)

The separate instrumented build completed 25 cycles over 122.82 seconds. The first and last 12-sample medians of requested live Rust bytes differed by 26.0 KiB. The first and last five-cycle private memory medians rose from 78.79 to 82.79 MiB. The short diagnostic saw much less growth in outstanding Rust requests than in Windows private bytes. It cannot attribute the difference to the driver, heap retention, native libraries or a leak. Resolving it requires allocation-stack evidence over a longer run.

Phase 3 stops here. The preview is for review only. The original Electron application remains the shipping build.
