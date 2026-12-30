# Phase 5 · Recovery and regression

**Cutover is blocked.** Electron remains the default. No installer, profile replacement, pilot or default launch change is included.

[Recovery and rollback](RECOVERY.md) · [Screen report](screens.md) · [Interactive comparison](review.html) · [Timing](timing.txt) · [Memory](stability.txt)

## Validation boundaries

The available PC runs Windows 11 on a Core i3-10105 with Intel UHD Graphics 630, driver 31.0.101.2140, and the Ultimate Performance power plan. The 1920 × 1080 display is at 100% scaling. Windows reports 74 Hz. The traces use the existing nominal 75 Hz target. Only one hardware configuration was available. Minimum and typical hardware have not both been verified. The larger render scales are application simulations on the same machine. They do not cover real monitor transitions.

## Data

[Restart and rollback instructions](RECOVERY.md) include the interchange format, non-destructive CLI and evidence. The opt-in profile is separate from Electron and from the existing default Rust preview. The four original import scenarios were exercised with isolated, synthetic data. A changed destination rejects reimport. The two Electron launches after native edits separately checked the untouched baseline and an exported copy. This is a rehearsal and does not authorize a live migration.

## Redraw and resource traces

[Benchmark runner](../../apps/desktop-rust/phase5-check.ps1) · [Six validated traces](timing.txt) · [First navigation trace](mixed-1/dx12-wide-no_vsync-paced-pages.txt) · [First resource trace](mixed-1/dx12-wide-no_vsync-paced-resources.csv)

The regular release ran three 60-second mixed workloads per backend after a three-second warmup. The 1920 × 1032 paced runs used no_vsync. Every run checked all ten navigation routes. The driver cycles HUD states, injects sample rows, sends paging events, requests terminal bursts, and enters Chat and Modules. The title checks are route assertions. They cannot measure individual input latency. The separate 30-minute test also exercised rapid navigation. The app has one active route at a time.

| Backend | Within 14.67 ms by run | Worst redraw interval | Over 50 ms | Mean process CPU by run | GPU 3D by run |
| --- | --- | ---: | ---: | --- | --- |
| DX12 | 99.667%, 99.911%, 99.889% | 28.266 ms | 0 | 1.40–1.49% | 62.20–63.64% |
| Vulkan | 99.801%, 99.934%, 99.911% | 26.830 ms | 0 | 1.25–1.43% | 66.27–68.73% |

GPU figures use the maximum sampled process 3D engine per polling interval. These mixed workloads are different from the [Phase 0 Electron standby workload](../phase-0/README.md), so they cannot establish a speedup against Electron. All six traces pass the callback proxy. The separate [DWM timing stream](mixed-dwm.csv) on [another DX12 run](mixed-composition.log) reports repeated desktop vblank timestamps. Its displayed-frame fields remained zero. Desktop refresh and application callbacks cannot establish physical presentation or input-to-visible latency.

## Measured improvement

[History baseline](baseline.log) · [After optimization](optimized.log) · [Regression tests](test-final.log)

The diagnostic test constructs 1,000 synthetic messages and the first view, then filters and constructs six result views. Over 40 iterations, history preparation fell from 11.568 to 2.012 ms p95 and the six-query sequence from 6.849 to 1.531 ms p95. The preview caches folded text, folds the query once and parses Markdown on first display. The regression verifies 20 initially parsed messages and compares filtered results with the original predicate. These numbers measure Rust view preparation and exclude presentation. Both microbenchmarks ran during the stability workload.

## Stability

[30-minute samples](soak/stability.csv) · [Window assertions](soak/events.txt) · [Allocation samples](mixed-alloc/reopen.stderr) · [Summary](stability.txt)

The 1,800.06-second trial completed 345 HUD cycles, 1,380 size changes, 345 minimize/restore pairs, 69 overlay round trips, 621 rapid route checks and 69 terminal burst checks. Handles went from 410 to 403. Shared GPU memory rose from 64.18 to 66.22 MiB. Private memory increased from 92.94 to 116.42 MiB (+23.48 MiB). Five-minute medians rose from 97.54 to 116.06 MiB. The [Phase 3 issue](../phase-3/README.md) therefore remains open. This long trial started before the history optimization and the final profile bounds integration. Some compilation and synthetic recovery work ran concurrently. It is stability evidence for the earlier build, not certification of the final executable.

[Compare both endurance traces](memory.html) · [Final samples](final-soak/stability.csv) · [Final allocations](final-soak/reopen.stderr) · [Final window assertions](final-soak/events.txt)

The revised build with allocation tracking completed 346 cycles in 1,805.095 seconds without an assertion failure. It exercised 1,384 resizes, 346 restores, 70 overlay round trips, 630 rapid route checks and 70 bursts. Private memory rose from 85.94 to 113.13 MiB (+27.18 MiB). Successive five-minute medians were 90.58, 95.15, 98.94, 102.92, 106.98 and 110.96 MiB. Shared GPU memory rose from 63.77 to 65.99 MiB and handles fell from 411 to 404.

After the first ten seconds, the first and last ten samples of live Rust allocation requests had medians of 3.537 and 3.583 MiB. This counter excludes allocator overhead and external allocations. The source of private memory growth remains unresolved. The builds, instrumentation and starting conditions differ, and release tests overlapped startup. The two runs cannot isolate the effect of the optimization on process memory.

## Visual coverage

[Screen-by-screen report](screens.md) · [Comparison viewer](review.html) · [Validation results](visual.txt) · [Phone comparison](device.jpg)

The native driver captured 29 views across three themes at six settings, for 522 PNGs. The settings were 1920 × 1032, 1280 × 800, 400 × 620 and simulated 125%, 150% and 200% rendering of the wide view. Overlay has its own dimensions. File integrity and dimensions were checked on every capture. The 28 matching desktop references comprise 22 at 1920 × 1032 and six at 1280 × 800. Select 1280 × 800 in the viewer for secondary Task Manager and Phone screens. Electron's overlay has no directly matched Phase 0 capture. Additional scales and native themes are provided for inspection without a per-screen reference claim.

Mean absolute RGB channel error on the Matrix dashboard was 5.561/255 at desktop size and 9.362 at minimum size. The largest paired difference was 18.269 for New Device. The reference has longer setup steps, a code row and additional icons. The native preview displays an offline warning, shorter cards and a Back button. [Appearance settings](matrix/wide-0-settings-appearance.png) scored 12.93. Differences in card layout, typography, iconography, network pose and theme controls remain visible. Small-window navigation still clips tab labels. These scores are descriptive and cannot confer visual approval.

## Remaining gates

Keep Electron as the default. Trace retained process memory, resolve screen differences and the missing overlay reference, then repeat on minimum and typical hardware with physical DPI transitions. Measure per-window presentation and input-to-visible latency independently. The earlier 536.68 ms gap did not recur in the six timed trials. Its cause remains unverified. See the [Phase 6A follow-up](../phase-6a/README.md) for DX12 endurance, overlay and timing updates.

## Reproduce

PowerShell 7 from apps/desktop-rust. The alternate target directory avoids replacing an active preview. The scripts require the existing local Electron build and dependencies. Use a new trial name for every run.

~~~powershell
$build = 'target/phase5/release'
$bin = "$build/jarvis-probe.exe"
$report = '../../docs/phase-5'
cargo fmt --check
cargo build --release --locked --target-dir target/phase5 --bins --examples
cargo test --release --locked --target-dir target/phase5
cargo test --release --locked --target-dir target/phase5 history_workload -- --ignored --nocapture
cargo clippy --release --locked --target-dir target/phase5 --all-targets --all-features -- -D warnings
$trial = 'sample-' + [guid]::NewGuid().ToString('N')
& "$report/electron.ps1" -Trial $trial -Step record
./recovery-check.ps1 -Trial $trial -Binary $bin
& "$report/electron.ps1" -Trial $trial -Step rollback
& "$report/electron.ps1" -Trial $trial -Step exported
./matrix.ps1 -Binary $bin -Trial "$trial-images"
./phase5-check.ps1 -BuildDir $build -Trial $trial
./shell-check.ps1 -Regression -Hud -BuildDir $build -Allocator -DurationSeconds 1800 -Trial "$trial-long"
~~~

The analysis scripts use the archived trial names. The screenshots for the 1280 × 800 fixtures are stored separately in fixture. For a new evidence set, point the analysis scripts to the new trial folders. Run screen capture and timed profiling separately. [Release tests](verified.log) passed 31 tests with the performance diagnostic explicitly run separately. [Clippy](clippy.log) passed with warnings denied.
