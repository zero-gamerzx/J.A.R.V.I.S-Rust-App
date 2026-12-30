# Phase 6A · Windows side-by-side pilot

**Revision 10 · Cutover blocked.** Electron remains the default. The unsigned pilot uses DX12 and a separate data directory. Testing used disposable profiles. The original application and live data remain unchanged. PowerShell 7.4 or later is required.

[Performance evidence](perf/README.md) · [Installed endurance](perf/release10.txt) · [Previous revision 8](revision8.md) · [Earlier memory comparison](perf/memory.html)

## Validation

- During [1,800.519 seconds](../phase-5/installed10/stability.csv), the installed pilot completed 346 cycles, 1,384 resizes and 346 restores. Median private memory stayed within 0.004 MiB across the last five five-minute windows. Shared GPU memory held at 67.762 MiB in those windows.
- The worst interval across [200 transitions](perf/route10.log) was 35.099 ms. The [150 Chat checks](perf/chat10.txt) peaked at 22.134 ms. All [4,604 Chat uploads](perf/chat10-animation.txt) advanced.
- The first [three mixed runs](perf/timing10.txt) peaked at 36.225 ms. Their callback budget rates of 98.694%, 98.537% and 98.606% fell below 99%. [All 11,340 shader uploads](perf/animation10.txt) advanced in time. These are application timestamps. Per-window presentation and input-to-visible latency still require physical validation.
- The [three repeats](perf/confirm10.txt) reached 98.694%, 99.203% and 98.915% within budget. Their worst interval was 30.645 ms. [Animation timestamps](perf/confirm10-animation.txt) advanced on every recorded background upload. Across six runs, one reached 99%.
- [Isolated recovery](perf/recovery10.log) preserved the input SHA-256. Electron reopened the original synthetic CODE MODE profile and the exported COWORK MODE copy. No live settings were imported.
- [35 active tests](perf/tests10.log), formatting, [Clippy](perf/clippy10.log), [lifecycle](perf/lifecycle10.log), [bounds](perf/bounds10.log), [offline startup](perf/offline10.log) and [pointer interactions](perf/pointer10-final.log) passed. One diagnostic test is ignored by the default suite.
- [All three Text-to-Speech captures matched](perf/screens10.txt). Only the three intentional overlay comparisons changed against the earlier native baseline. The [forced Electron reference](perf/electron-overlay.png) is opaque. The revised native overlay is closer on the measured dark backdrop and differs more on white. [Comparison results](perf/overlay10.txt) remain open for review.
- The [Vulkan VSync diagnostic](../phase-5/vk10-vsync/stability.csv) crossed the 512 MiB shared-memory growth limit after eight cycles and stopped. The installed pilot launcher selects DX12. The alternative backend remains unsuitable on this machine.

Phase 6B remains paused. Original Electron parity, reliable frame pacing, mixed-DPI transitions, presentation measurements and additional hardware coverage remain open. See the [Phase 5 screen report](../phase-5/screens.md).

## Use and rollback

Use the files in apps/desktop-rust/target/pilot10. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages10.log) before extraction. Extract pilot-10.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot10/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-10
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-10
~~~

