# Phase 6A · Revision 28 single-monitor Windows pilot

**Keep Electron as default.** The separate native pilot now launches with Vulkan in low-latency mode on this Intel UHD 630 system. DX12 remains available per launch. [Previous report](revision26.md).

## Validation

[39 release tests](perf/all101.log), [strict Clippy](perf/clippy101.log), [installation, upgrade, rollback and isolated Electron fallback](perf/check-101.log), [offline startup](perf/offline-101.log) and [window restoration](perf/bounds-101.log) passed. [Rust Anything evidence](perf/behavior37/gates.log) is carried forward for unchanged deterministic helpers. The changes affect presentation and test instrumentation. Visual and GPU results are assessed independently.

## Visual review

The Appearance screen now uses the Electron theme names, descriptions, symbols, selection mark, circular swatches and revised text spacing. Its mean absolute RGB channel difference fell from 8.515 to 8.252 out of 255. The [29-screen average](perf/visual101.md) fell from 5.310 to 5.301. [All 522 captures](perf/review101.html) passed dimension and completeness checks. [72 paired theme and size comparisons](perf/scaled101.html) averaged 9.500. Native text, effects and offline content still differ. Scaling was simulated on the single display.

## Memory

The [blank DX12 window](perf/blank-79.log) retained 1,822 live 87-byte blocks five seconds after exit from its window loop, up from 26 before 900 resizes. The [Vulkan dashboard](perf/shell-vk82.csv) reached 49 after 300 resizes and held there through 900. The backend change avoids that growth in the default pilot. It leaves the DX12 fallback affected. See [kernel versus legacy counters](perf/vulkan-accounting.md).

The [installed release](perf/release104.txt) ran 1,803.214 seconds through 345 cycles, 1,380 resizes and 69 overlay transitions. [Five-minute medians](perf/memory102.txt) for GPU commitment and usage rose from 94.729 to 95.055 MiB and held at 95.055 for the final four windows. Private memory rose from 108.969 to 112.527 MiB then eased to 111.908. Handles stayed at a median of 386. This establishes a plateau for this run only. The legacy shared counter still climbed to a peak of 28,115 MiB.

## Timing

The synchronized Vulkan build [passed wide desktop cadence](perf/pixel95.txt) but [missed the 50 ms input p95 target](perf/latency95.txt). Two experiments suppressing redundant animation requests [missed scrolling](perf/latency99.txt) or [regressed several actions](perf/latency100.txt). Both were removed. The first rebuilt package was discarded after detecting a stale binary. The validated package was rebuilt from source and checked against the release executable.

The first route tests [lost a trial](perf/timing101.txt) and [sampled a closed window](perf/timing102.txt). The benchmark now schedules samples against elapsed time so query and interaction costs no longer accumulate across the run. Desktop capture buffers timestamps before writing CSV to avoid blocking frame acquisition on output. It measures changes within a dashboard region at 75 Hz. These samples cannot establish physical panel scanout or hardware input latency.

A [subsequent run](perf/repeat103.log) attempted to collect GPU counters after process termination. The benchmark now checks for exit before treating a missing counter as a failure. [Three clean runs](perf/timing104.txt) each covered 11 route observations. Callback compliance was 99.889%, 99.978% and 99.956%, with a maximum gap of 17.380 ms. Each run retained 11 resource samples.

[All 120 synthetic input events](perf/latency102.txt) matched desktop changes. P95 in milliseconds was 28.630 typing, 14.096 scrolling, 26.806 dragging and 26.994 switching. The worst single observation was 35.287 ms.

[Dashboard pixel timing](perf/pixel102.txt) uses a 14.67 ms budget and requires 99% compliance, with no gap over 50 ms. Trials 1–3 at 1280×800 passed at 99.467%, 99.889% and 99.844%. Trials 4–6 at 1920×1032 reached 93.867%, 98.800% and 99.044%. The longest interval was 40.050 ms. Trial 4 had repeated two-refresh gaps without accumulated capture frames. Wide desktop cadence and exact visual parity remain open. Phase 6B has not started.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot28. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages101.log) before extraction. Extract pilot-28.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# For a separate DX12 session, close the pilot first and use
# ./setup.ps1 Run -Backend dx12
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot28/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-28
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-28
~~~




