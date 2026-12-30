# Phase 6A · Windows side-by-side pilot

**Revision 11 · Phase 6B remains blocked.** The unsigned pilot uses DX12. Electron remains the default. Testing used disposable profiles and left the original application and live data unchanged.

[Package hashes](perf/packages11.log) · [Installed release measurements](perf/release11.txt) · [Earlier revision 10](revision10.md)

## Frame pacing and memory

The shell now composites its translucent panel over the same dark page as Electron. The standalone overlay probe retains its transparent surface. The following results come from one Intel UHD 630 system at 75 Hz and 1920 × 1032. Six 60-second mixed-workload trials met the 99% callback target. A different session or system load may affect timing. The trials do not establish that transparency alone caused earlier frame gaps.

| Run | Within 14.67 ms | Worst gap |
| --- | ---: | ---: |
| [Release 1](perf/timing11.txt) | 99.823% | 24.253 ms |
| Release 2 | 99.867% | 24.678 ms |
| Release 3 | 99.779% | 25.151 ms |
| [Installed 1](perf/installed-timing11.txt) | 99.779% | 23.837 ms |
| Installed 2 | 99.801% | 23.826 ms |
| Installed 3 | 99.690% | 30.861 ms |

[Release](perf/animation11.txt) and [installed](perf/installed-animation11.txt) animation timestamps advanced throughout. Per-window presentation times and input-to-visible latency remain unverified. The [installed endurance run](../phase-5/installed11/stability.csv) lasted 1,803.54 seconds with 1,388 resizes, 347 restores and 70 overlay cycles. Median private memory held at 92.727 MiB over the final three five-minute windows. Median shared GPU usage was 67.953 MiB and median handle count was 414 in all six windows.

The [200 navigation transitions](perf/route11.log) peaked at 23.478 ms. The [150 Chat checks](perf/chat11.txt) peaked at 22.817 ms with 99.547% within budget. All [4,641 Chat uploads](perf/chat11-animation.txt) advanced. [Isolated recovery](perf/recovery11.log) preserved the input hash and Electron reopened both the original synthetic profile and the exported copy.

## Overlay comparison

| [Forced Electron renderer](perf/overlay.cjs) | Native shell |
| --- | --- |
| ![Electron](perf/electron-overlay.png) | ![Revision 11](../phase-5/pilot11visual/fixture-0-overlay.png) |

The [alpha and compositing check](perf/overlay11.txt) passes in all three themes. Revision 10 fails the same alpha test. RGB mean absolute error against Electron was 1.1562 out of 255 on each of the three backdrops. The output is opaque at the corners, matching Electron. Small icon and antialiasing differences remain. [Strict revision 3 comparison](perf/screens11.txt) still flags the three deliberately changed overlay images. The other 84 images matched exactly. These are native regression fixtures, separate from full Electron parity.

## Vulkan resize measurement corrected

The [root-cause investigation](perf/vulkan-accounting.md) traced the apparent leak to a misleading Windows shared-memory counter. DXGI returned to zero after device destruction. During the [30-minute Vulkan run](../phase-5/kernel13-vulkan/stability.csv) kernel-reported commitments peaked only 164 KiB above the first sample. The previous shared counter still reached 29.31 GB. The 512 MiB safety limit now checks committed bytes and budget usage. A [default-path repeat](../phase-5/auto13-vulkan/stability.csv) verified automatic selection of the sampler. All six new mixed runs exceeded 99% within the callback budget. DX12 remains the pilot default.

## Checks

[Release tests](perf/tests11.log) passed 35 active cases with one ignored. Formatting, [Clippy](perf/clippy11.log), [installer lifecycle](perf/lifecycle11.log), [saved bounds](perf/bounds11.log), [offline launch](perf/offline11.log) and [pointer interactions](perf/pointer11.log) passed. Physical mixed-DPI testing, additional hardware, presentation timing and full Electron visual review remain open.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot11. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages11.log) before extraction. Extract pilot-11.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot11/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-11
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-11
~~~


