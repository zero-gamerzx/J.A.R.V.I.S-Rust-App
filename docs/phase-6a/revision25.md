# Phase 6A · Revision 25 Windows pilot

**Decision** — Keep Electron as default and DX12 for the isolated native pilot. The latest single-monitor pilot passed installation, recovery, timing and endurance checks on Intel UHD 630 at 75 Hz. Two native heap blocks per tested resize and residual image differences remain. [Revision 24](revision24.md) retains the original comparison.

## Resize investigation

The [controlled workload](../../apps/desktop-rust/pilot/heap-controls.ps1) isolated resize, minimize and inspection. [12,000 title reads](perf/inspect68.log) did not reproduce the pattern. A [size histogram](perf/resize70.py) compares allocated blocks without collecting their contents. The table shows additional live 87-byte Windows heap blocks per 300 resize requests after the first batch.

| Configuration | Second batch | Third batch |
|---|---:|---:|
| [DX12 dashboard before](perf/shell-70.csv) | 900 | 900 |
| [DX12 blank before](perf/blank-70.csv) | 900 | 900 |
| [Vulkan blank](perf/vk-70.csv) | 0 | 0 |
| [DX12 blank with reusable viewport uploads](perf/blank-74.csv) | 600 | 600 |
| [Same control with a third presentation buffer](perf/blank-75.csv) | 900 | 900 |
| [DX12 dashboard with reusable uploads](perf/shell-77.csv) | 600 | 600 |

Revision 25 uses a [local cryoglyph 0.1.0 patch](../../apps/desktop-rust/vendor/cryoglyph/PATCH.md) for viewport uniforms. The two-buffer configuration is unchanged. The experimental third buffer was confined to a diagnostic build. The remaining block count scales with the number of DX12 presentation buffers. This does not establish which component retains the blocks. The [Vulkan run](perf/vk71.txt) passed 346 cycles with live GPU usage settling at 94.633 MiB. Its final private median was 111.875 MiB. The legacy shared counter is [unreliable for Vulkan](perf/vulkan-accounting.md). The [Vulkan](perf/cadence76.txt) and [DX12](perf/cadencedx76.txt) desktop captures both accumulated frames and cannot resolve individual presentation intervals.

## Validation

* [Installed endurance](perf/release78.txt) completed 1,804.674 seconds, 346 cycles, 1,384 resizes, 346 restores, 70 overlays, 630 rapid actions and 70 bursts. Shared GPU and handle medians held at 69.379 MiB and 396 in all six windows. Private medians were 94.113, 94.393, 94.523, 94.523, 94.523 and 94.707 MiB. Window two to six rose 0.314 MiB versus [0.438 MiB previously](perf/release66.txt). Absolute final memory was 1.457 MiB higher. This single pair of runs does not establish zero drift or lower overall memory.
* [Three foreground DXGI runs](perf/stats78-presentation.txt) yielded 99.533%, 99.533% and 99.489% one-refresh lower bounds. Longest interval was three refreshes (40 ms). [Packaged callbacks](perf/timing78.txt) met budget 99.690–99.778% of the time with a 24.626 ms maximum.
* [Input](perf/latency78.txt) matched 120/120 synthetic events. P95 typing, scrolling, dragging and switching were 38.831, 27.006, 40.013 and 37.752 ms. Worst drag was 61.261 ms. Physical input hardware and scanout are excluded.
* [Accessibility](perf/accessibility-78.log) verified control names, keyboard focusability, MSAA round trips, single-line ValuePattern and multiline TextPattern with Unicode. The earlier finding was a test mismatch. [Microsoft's control pattern guidance](https://learn.microsoft.com/en-us/dotnet/api/system.windows.automation.valuepattern.setvalue?view=windowsdesktop-10.0) explains the distinction. [Keyboard](perf/keyboard-check-78.log), [module](perf/module-check-78.log) and [utility](perf/utility-check-78.log) checks passed.
* [522 captures](perf/review78.html) across three themes and six settings passed size checks. [All 29 scores](perf/visual78.md) matched the pointer-isolated revision 24 run, averaging 5.679 mean channel error out of 255. [72 additional comparisons](perf/scaled78.html) averaged 9.583. The General settings difference disappeared with the test window parked away from the pointer. [Ten native captures](perf/review78.log) differed in a Task Manager navigation region at simulated 150% and 200%. Electron and native rendering remain visually distinct.
* [39 release tests](perf/all78.log), formatting and [strict Clippy](perf/clippy78.log) passed. The [nine existing Rust Anything gates](perf/behavior37/gates.log) cover unchanged deterministic helpers. GPU and visual changes were tested separately. [Lifecycle](perf/lifecycle78.log), [bounds](perf/bounds78.log), [offline startup](perf/offline78.log), uninstall and isolated Electron fallback passed.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot25. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages78.log) before extraction. Extract pilot-25.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot25/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-25
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-25
~~~




