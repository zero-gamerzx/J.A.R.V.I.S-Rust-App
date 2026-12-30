# Phase 6A · Revision 26 single-monitor Windows pilot

**Decision** — Keep Electron as default. The separate Windows pilot uses DX12 by default and supports Vulkan per launch. Vulkan avoids the reproducible DX12 allocation pattern on this Intel UHD 630 PC, with higher private memory and less presentation evidence. No cutover. [Prior report](revision25.md).

## Memory and resize controls

The [blank DX12 window](perf/blank-79.log) went from 26 to 1,826 live 87-byte blocks after 900 resizes. Five seconds after its event loop returned, 1,822 remained. The [full Vulkan dashboard](perf/shell-vk82.csv) went from 46 to 49 during the first 300 resizes and held at 49 after 600 and 900. This addresses the resize pattern through backend selection. It does not repair DX12 or prove a flat private working set. The switch only affects the pilot process. The next normal launch returns to DX12.

| Installed revision 26 | DX12 | Vulkan |
|---|---:|---:|
| Duration in seconds | 1,801.382 | 1,803.760 |
| Cycles | 348 | 346 |
| First / last private five-minute median, MiB | 91.582 / 100.047 | 110.543 / 113.648 |
| Last three private medians, MiB | 99.918 / 99.918 / 100.047 | 113.729 / 113.629 / 113.648 |
| Last three GPU medians, MiB | 71.172 each, shared | 95.918 each, kernel commitment |
| Median handles across six windows | 396 | 386 |

The GPU columns use different counters. [DX12 series](perf/memory85.txt) and [Vulkan series](perf/memory86.txt) include early increases. The [Vulkan shared counter](perf/vulkan-accounting.md) accumulates retired resources. Live kernel commitment peaked at 95.926 MiB. [DX12](perf/release85.txt) and [Vulkan](perf/release86.txt) verified the same installed executable and archive.

## Visual review

The Task Manager now has separate sidebar and content surfaces, six navigation icons, a selected-tab indicator, and reference spacing. Only frozen captures suppress sidebar hover. [DX12 comparisons](perf/visual85.md) improved all six Task Manager screens versus revision 25. The other 23 matched their previous error scores. Average absolute RGB channel error on the 0–255 scale fell from 5.679 to 5.321. [Vulkan comparisons](perf/visual84.md) averaged 5.310. Native text, effects and offline content still differ from Electron.

[DX12 gallery](perf/review85.html) and [Vulkan gallery](perf/review84.html) each cover 522 captures. The [DX12](perf/scaled85.html) and [Vulkan](perf/scaled84.html) matched four-screen sets averaged 9.583 and 9.580. [All 174 repeated captures](perf/scales88.txt) at simulated 150% and 200% were pixel-identical to the final DX12 set. This measures repeatability on one screen. [An earlier capture](perf/review83.log) failed size validation and was replaced by a complete rerun.

## Performance and interaction

[DXGI foreground trials](perf/stats85-presentation.txt) yielded 99.600%, 99.667% and 99.511% one-refresh lower bounds at 75 Hz. Maximum observed interval was 40 ms. These figures apply only to DX12. [Initial release](perf/timing85.txt) included a 67.821 ms callback gap during chat history display. [Three repeat runs](perf/timing87.txt) passed with a maximum of 24.862 ms. [Vulkan callbacks](perf/timing86.txt) passed 3/3 with a maximum of 46.180 ms. Callback intervals cannot establish physical Vulkan presentation timing.

[DX12 input](perf/latency87-dx12.txt) and [Vulkan input](perf/latency87-vulkan.txt) matched 240 synthetic events. All p95 values were below 50 ms. Individual outliers included 107.022 ms typing on DX12 and 62.527 ms switching on Vulkan. [Targeted repeats](perf/latency88.txt) peaked at 27.021 and 53.317 ms respectively.

[39 release tests](perf/all83.log), formatting, [strict Clippy](perf/clippy83.log), [accessibility](perf/accessibility-87.log), [keyboard](perf/keyboard-check-87.log), [modules](perf/module-check-87.log) and [utilities](perf/utility-check-87.log) passed. The [Rust Anything gates](perf/behavior37/gates.log) cover unchanged helper logic. Visual tests cover the navigation changes.

[DX12 lifecycle](perf/lifecycle85.log), [Vulkan lifecycle](perf/lifecycle84.log), [stale bounds](perf/bounds85.log) and [offline startup](perf/offline85.log) passed. The [initial fallback close](perf/lifecycle83.log) timed out. Both subsequent isolated Electron launches closed cleanly. Original Electron data was not used.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot26. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages83.log) before extraction. Extract pilot-26.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# For a separate Vulkan session, close the pilot first and use
# ./setup.ps1 Run -Backend vulkan
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot26/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-26
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-26
~~~




