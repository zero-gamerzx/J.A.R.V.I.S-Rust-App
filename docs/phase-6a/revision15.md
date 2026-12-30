# Phase 6A · Revision 15 single-monitor pilot

Electron remains the default. This unsigned Windows DX12 pilot uses isolated profiles. The validation scope is one 1920 × 1080 display at 75 Hz on Intel UHD 630. Simulated scaling covers 125%, 150% and 200%. Moving between physical displays and results on another PC are outside this run.

[Review all screens](perf/review20.html) · [29 matched pairs](perf/visual20.md) · [Package hashes](perf/packages15.log) · [Revision 12](revision12.md)

## Visual review

The [previous comparison](perf/visual16.md) and [current comparison](perf/visual20.md) use the same Electron captures. Mean absolute RGB channel error fell from 8.879 to 7.306 across eight Settings screens, a 17.7% reduction. The mean over 29 matched pairs fell from 7.484 to 7.050 on a 0–255 scale. Each screen carries equal weight.

| Settings screen | Before | Revision 15 |
|---|---:|---:|
| General | 11.114 | 9.330 |
| Appearance | 10.903 | 9.944 |
| AI Parameters | 7.460 | 6.194 |
| Behaviors | 7.098 | 6.548 |
| API Keys | 11.022 | 8.770 |
| Permissions | 6.630 | 5.838 |
| Security | 7.936 | 5.909 |
| About | 8.865 | 5.915 |

The updated cards use the Electron default opacity for new profiles and preset resets. Existing saved opacity remains intact on load. General uses a narrower designation card and full-width voice choices. Behaviors uses two columns on wide screens. Provider rows stack on small windows. The locked vault has a separate dark panel and About identifies the native preview.

All 522 files passed size and integrity checks. The [viewer test](perf/viewer-test20.cjs) exercised four comparison modes and all 522 links. The 378 files outside Settings matched the previous capture set byte for byte. Only 29 pairs have Electron reference images. [Overlay alpha and compositing](perf/overlay20.txt) passed across three themes and three backgrounds.

Exact visual parity remains open. The largest remaining errors are Appearance, Device Uplink and Digital Documentation. Fonts, icons, backdrop effects, sample content and offline controls still differ. The preview never saves or transmits API keys. Vault access and update services remain unavailable. A lower global pixel error alone cannot establish equivalence.

## Behavior and installation

[Release tests](perf/test20.log) passed 36 active tests with one ignored. Formatting and [strict Clippy](perf/clippy20.log) passed. The unchanged utility functions matched [65 recorded Rust Anything cases](perf/diff18.log), [148 fresh inputs and 150 perturbations](perf/gate18.log). Those cases cover word counting, note validation and matching. Layout is evaluated separately.

[Keyboard and preference restart](perf/utility20.log), [pointer](perf/pointer15.log), [install, upgrade, downgrade rejection, restart, uninstall and isolated Electron recovery](perf/lifecycle15.log), [window bounds](perf/bounds15.log) and [network-isolated launch](perf/offline15.log) passed.

## Timing and response

Three 60-second [release callback runs](perf/timing20.txt) measured 99.867%, 99.778% and 99.845% within the 14.67 ms threshold. Worst gap was 26.260 ms. One [revision 13 run](perf/timing13.txt) had a 62.848 ms gap, including 13.948 ms constructing sample chat history and 39.455 ms building the view. The outlier did not recur in the final runs. Its underlying cause remains unconfirmed.

A [separate diagnostic executable](../../apps/desktop-rust/pilot/build-stats.ps1) recorded [DXGI presentation statistics](perf/presentation20.txt) in three foreground trials. The one-refresh lower bounds were 99.600%, 99.711% and 99.644% across 4,498 refresh periods each. Maximum observed gap was three refreshes, about 40 ms. Each trace began with a disjoint reading before valid data. The [analysis](perf/stats14.py) checks for subsequent errors. The sampler is excluded from the packaged binary.

[Desktop response](perf/latency20.txt) matched 30 of 30 synthetic inputs per action. The 95th percentiles were 26.978 ms typing, 27.080 ms scrolling, 27.009 ms dragging and 37.538 ms switching. One switch took 51.034 ms. These measure posted input to a changed desktop region, excluding physical input and panel scanout.

## Endurance

The [installed revision 15 test](perf/release15.txt) ran for 1,803.965 seconds with 349 cycles, 1,396 resizes, 349 restores, 70 overlay cycles and 70 terminal bursts. The executable hash matched the package. Shared GPU memory increased from 63.676 to 69.949 MiB and held a 69.949 MiB median for the last five consecutive five-minute windows. Median handle count was 403 in every window. Private memory increased from 95.242 to 97.488 MiB. Five-minute medians were 95.242, 96.906, 97.098, 97.102, 97.102 and 97.359 MiB. This run shows a plateau in shared GPU usage. It does not establish zero private memory growth or guarantee stability beyond 30 minutes.

Phase 6B remains pending visual acceptance and explicit cutover approval. The [previous Vulkan accounting analysis](perf/vulkan-accounting.md) remains separate from this DX12 package.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot15. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages15.log) before extraction. Extract pilot-15.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot15/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-15
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-15
~~~




