# Phase 6A · Revision 24 single-monitor pilot

**Keep Electron as default.** The final package passed the Windows pilot checks on Intel UHD 630 at 75 Hz. Residual image differences and small private memory growth remain. This is a side-by-side pilot. [Previous report and display setup](revision21.md).

## Frame pacing

The [action timestamps](perf/transitions66.log) place the repeatable 66.7 ms interval after entering Modules from Chat. Separating page changes from navigation also reproduced it. Disabling icons, preparing layout alone and rendering a hidden editor at startup did not reliably fix it. Those experiments are absent from revision 24. The shared module editor now uses 13 px, matching control text. The results support the change empirically. They do not identify a specific driver or text rasterizer defect.

[Initial diagnostic](perf/stats63-presentation.txt) had one interrupted DXGI trace with a multi-second callback gap. It was excluded from passing runs. [First repeat](perf/stats64-presentation.txt) and [second repeat](perf/stats65-presentation.txt) passed all six foreground trials with the same application source as the release. One-refresh lower bounds ranged from 99.444% to 99.667%. The largest observed interval was three refreshes (40 ms). [Packaged runs](perf/timing66.txt) passed 3/3 with 99.712–99.779% in budget and maximum callback interval 24.700 ms. These are separate tests.

## Memory and stability

[Installed package](perf/release66.txt) ran 1,803.453 seconds with 349 cycles, 1,396 resizes, 349 restores, 70 overlay cycles, 630 rapid actions and 70 bursts. Each five-minute median was 67.855 MiB shared GPU memory and 396 handles. Private memory medians were 92.652, 92.812, 92.906, 92.965, 93.055 and 93.250 MiB. The rise from window two to six was 0.438 MiB. The run does not establish a long-term plateau.

A separate [30-minute allocator diagnostic](perf/heap44.txt) on revision 21 found the same 0.574 MiB increase in process private bytes and default heap commitment between windows two and six. Live Rust allocations grew 0.008 MiB and default heap allocated bytes grew 0.344 MiB. This narrows the investigation but does not identify the allocation owner. [Earlier Vulkan investigation](perf/vulkan-accounting.md) is separate from this DX12 run.

## Visual and interaction checks

[Browse the captures](perf/review66.html) and [29 matched scores](perf/visual66.md). Task Manager now uses per-tab search prompts, proportional columns, narrow labeled fields and adjusted chart spacing. [All six Task Manager views and Text-to-Speech improved](perf/review66.log) versus revision 21. General settings increased from 7.975 to 8.029 in one 257 × 48 control region. The other 21 held steady. Mean absolute channel error fell from 5.767 to 5.681 out of 255. All 522 captures checked. The [separate 72 comparisons](perf/scaled66.html) averaged 9.589 versus 9.583 in revision 21 and 11.717 in revision 17. These include simulated scaling on one monitor. Native glyphs, dynamic effects and unavailable offline services still differ.

[Initial input capture](perf/latency66.txt) missed two scrolling observations. [Complete set with scroll rerun](perf/latency67.txt) matched 120 events. P95 was 40.867 ms typing, 26.928 scrolling, 40.309 dragging and 27.140 switching. Worst typing was 50.069 ms. These are synthetic desktop measurements. [Keyboard](perf/keyboard-check-66.log), [modules](perf/module-check-66.log) and [utilities](perf/utility-check-66.log) passed. [Accessibility](perf/accessibility-66.log) passed the MSAA value round trip. UI Automation ValuePattern was unavailable on the tested control.

[39 release tests](perf/all66.log) and [strict Clippy](perf/clippy66.log) passed. The [nine Rust Anything gates](perf/behavior37/gates.log) cover unchanged helper logic and were reused. Layout and rendering were verified separately. [Lifecycle](perf/lifecycle66.log), [bounds](perf/bounds66.log), [offline](perf/offline66.log) and isolated Electron fallback passed. An earlier revision 22 fallback returned exit code 1 on close. Its [repeat](perf/lifecycle48.log) and revisions 23 and 24 completed successfully.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot24. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages66.log) before extraction. Extract pilot-24.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot24/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-24
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-24
~~~




