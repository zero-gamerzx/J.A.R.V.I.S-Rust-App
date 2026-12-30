# Phase 6A · Revision 31 single-monitor Windows pilot

**Keep Electron as the default.** The side-by-side pilot uses synchronized Vulkan on Intel UHD 630 at 75 Hz. Use the original Electron launcher for recovery. No production profile was migrated. Phase 6B has not started. [Revision 28](revision28.md) records the previous low-latency configuration.

## Installer and recovery review

[Package hashes](perf/packages111.log) identify the pilot and Electron recovery archives. [Lifecycle checks](perf/check-111.log) covered fresh installation, launch, upgrade with preserved data, rejected downgrade, restart with unreachable proxy, uninstall with retained profile and isolated Electron recovery. [Offline startup](perf/offline-111.log) and [stale window restoration](perf/bounds-111.log) passed. See the recovery procedure below for rollback.

[40 release tests](perf/all111.log) passed, including sustained input, missing paints and counter wraparound. [Strict Clippy](perf/clippy111.log) passed. Rust Anything replayed 3,699 previously recorded cases against the existing nine helper bridges. The [beat comparison](perf/diff109-beat-rs.log) retained the recorded 1e-15 tolerance and [ring](perf/diff109-ring-rs.log) checked one error by class. The other suites were [bounds](perf/diff109-bounds-rs.log), [chat](perf/diff109-chat-rs.log), [modules](perf/diff109-modules-rs.log), [panels](perf/diff109-panels-rs.log), [state](perf/diff109-state-rs.log), [utility](perf/diff109-utility-rs.log) and [visibility](perf/diff109-visible-rs.log). The deterministic helpers were unchanged since the [original verification](perf/behavior37/gates.log). Presentation changes were tested separately.

## Visual review

[522 captures](perf/review111.html) covered wide, minimum, fixture and simulated 125%, 150% and 200% scales. The [29-screen comparison](perf/visual111.md) improved from 5.301 to 4.999 average absolute RGB channel error out of 255. Apps improved from 4.679 to 3.123, General settings from 7.971 to 6.250 and Dashboard from 5.543 to 5.319. [72 theme and scale comparisons](perf/scaled111.html) averaged 9.526 versus 9.500 previously. [Per-screen changes](perf/review111.log) include small increases in speech, translation, documentation and gallery. These captures establish coverage on one display. The screens are not pixel-identical.

The updated dashboard uses a smaller sphere and computes shared light positions once per frame. Utility screens no longer blur the network behind nonexistent dashboard panels. Apps shows the search field when the sample library is available. General settings uses a responsive switch grid. Phone uses the same Android glyph as Electron, and speech tools label their offline state explicitly. Differences include text rasterization, randomized particles, sample content and native controls. Offline controls do not claim remote services are ready.

## Endurance and recovery risks

The [installed binary](perf/release111.txt) completed 1,803.492 seconds, 342 cycles, 1,368 resizes and 69 overlay transitions. [Five-minute medians](perf/memory111.txt) for live GPU usage and commitment held at 95.410 MiB for the last five windows. Private memory settled from 107.719 to 109.453 MiB, with the last four windows within 0.15 MiB. Median handles stayed at 393. The [legacy shared counter](perf/vulkan-accounting.md) continued to report retired allocations. The run shows a plateau on this device over the measured duration.

The optional DX12 diagnostic path still has [two retained 87-byte blocks per resize](revision26.md) even in a blank window. The pilot avoids that path by default. Keep Electron available if Vulkan is unavailable or the pilot exhibits data loss, timing regressions or crashes.

## Timing investigation

Synchronized presentation initially [missed input targets](perf/latency95.txt). The animation scheduler now yields two refresh slots to input-driven paints, limits repeated pauses during continuous input and checks whether the prior frame reached shader preparation before requesting another wake. This only applies to synchronized mode. Input handling stays on the normal event path.

[Revision 29](perf/timing109.txt) had a 409 ms outlier near Apps. Its trace placed 404 ms inside view construction. The empty Apps view now avoids constructing a search editor without searchable data. [Revision 30](perf/timing110.txt) cleared all three route runs but [missed wide desktop timing](perf/pixel110.txt). The extra per-pixel lighting calculation was removed. [Revision 31's first route set](perf/timing111.txt) had gaps up to 183.985 ms. Subsequent foreground captures encountered [loss of focus](perf/pixels111-1/display.stderr) and [occlusion](perf/input111-switch.log). No scores were assigned to incomplete captures. The cause of the route gaps was not proven by the focus loss.

## Final packaged checks

The [same executable and ZIP](perf/release112.txt) were verified against the installed endurance build. The repeat used the original thresholds. Three 60-second [mixed-route runs](perf/timing112.txt) reached 99.151%, 99.173% and 99.150% within budget. The longest callback gap was 39.386 ms. Mean GPU 3D usage was 58.18–60.46% and mean CPU was 1.17–1.23% across the three runs.

[Six independent foreground pixel runs](perf/pixel112.txt) measured actual changes in the dashboard region at 75 Hz, counting missing or accumulated frames against the budget. All six cleared 99% within 14.67 ms and stayed below 50 ms.

| Client area | First minute | Second minute | Third minute | Longest gap |
|---|---:|---:|---:|---:|
| 1280 × 800 | 99.756% | 99.800% | 99.822% | 26.490 ms |
| 1920 × 1032 | 99.533% | 99.667% | 99.556% | 27.067 ms |

[120 synthetic inputs](perf/latency112.txt) matched visible updates. P95 was 38.556 ms typing, 38.453 ms scrolling, 37.871 ms dragging and 37.429 ms switching. All four met the 50 ms p95 target. One scroll took 61.401 ms. Desktop-duplication timestamps measure Windows composition, not physical panel scanout.

[Utility controls](perf/utility-check-112.log), [speech and documentation](perf/module-check-112.log), [keyboard navigation](perf/keyboard-check-112.log) and [native accessibility probes](perf/accessibility-112.log) passed. These separate developer probes do not certify every screen with a screen reader.

**Pilot disposition.** Installation, recovery and the single-monitor pilot review are complete. The original launcher stays in place. Earlier timing failures, remaining image differences and the DX12 diagnostic issue are retained above for cutover review. The passing rerun cannot rule out stalls under desktop contention.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot31. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages111.log) before extraction. Extract pilot-31.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot31/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-31
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-31
~~~




