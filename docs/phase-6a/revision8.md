# Phase 6A · Windows side-by-side pilot

**Revision 8 · Cutover blocked.** Electron remains the default. Testing used isolated profiles and left the original application and live user data unchanged. The pilot is unsigned and requires PowerShell 7.4 or later.

[Performance investigation](perf/README.md) · [Memory comparison](perf/memory.html) · [Installed endurance](perf/release.txt) · [Earlier revision 3 report](revision3.md)

The installed DX12 pilot held median private memory at 94.762 MiB for the last 20 minutes of a 30-minute resize run. Three [mixed runs](perf/timing8.txt) peaked at 25.164 ms with [advancing shader time](perf/animation8.txt). Separate Chat and rapid navigation trials exceeded 50 ms. Phase 6B remains paused pending repeatable stress results, visual review, physical presentation and mixed-DPI checks, and second-machine coverage. Vulkan resize growth remains unresolved.

## Verification

- [Release tests](perf/confirm-tests.log) passed 34 cases with one ignored. Formatting and [Clippy](perf/confirm-clippy.log) passed.
- [Installer lifecycle](perf/lifecycle8.log), [saved window bounds](perf/bounds8.log) and [offline launch](perf/offline8.log) passed. The [isolated recovery rehearsal](perf/recovery8-final.log) preserved the input hash. Electron reopened the original synthetic CODE MODE profile and the exported COWORK MODE copy.
- [First visual comparison](perf/screens8.txt) and [repeat](perf/screens8-confirm.txt) each matched 85 of 87 revision 3 native images. Only Text-to-Speech varied, across different themes on each pass. Both repeat differences occupy the same 460 × 31 pixel region starting at (382, 335). The cause remains unverified. These checks compare native revisions. Original Electron parity remains open.
- The changes concern graphics uploads, scheduling and rendering. The isolated recovery check exercises persisted state separately from GPU measurements.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot8. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages8.log) before extraction. Extract pilot-8.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot8/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-8
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-8
~~~

