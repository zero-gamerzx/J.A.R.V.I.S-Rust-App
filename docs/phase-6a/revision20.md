# Phase 6A · Revision 20 Windows pilot

**Phase 6A single-monitor pilot review complete.** Keep Electron as the default. The native package is for isolated side-by-side use on the tested single-monitor configuration. [Previous pilot](revision17.md).

## Installer and recovery review

[Package hashes](perf/packages20.log) identify the revision 20 ZIP and the independent Electron fallback. [Lifecycle](perf/lifecycle20.log), [offline startup](perf/offline20.log) and [window bounds](perf/bounds20.log) covered clean install, upgrade, downgrade rejection, restart, profile preservation, stale bounds, uninstall and fallback launch. [Recovery](perf/recovery31.log) used a synthetic profile and checked export, restart and rejection of invalid, unsupported and conflicting writes. The original Electron app and user profile remain separate.

## Visual review

[Browse the 522 native images](perf/review31.html) or [compare 29 Matrix screens](perf/visual31.md). Mean absolute RGB channel error on the 0–255 scale fell from 5.959 to 5.771 versus [revision 17](perf/visual26.md). Six improved and 22 held steady. General settings rose from 8.053 to 8.087. Compared with the preceding capture, the change is confined to a highlighted control at x 973–1230, y 691–736. The other two themes match their previous native captures exactly.

[Compare 72 matched pairs](perf/scaled31.html) using the [score table](perf/scaled31.md). All 72 improved versus revision 17. Average error fell 18.1%, from 11.717 to 9.594. These are four screens across three themes and six viewport or scale settings. Keep this set separate from the 29-screen average. [Electron capture](perf/electron30.cjs) and [comparison](perf/scaled31.py) used matched image sizes. Scale simulation on one 1920×1080 display does not test a physical monitor transition.

Changes include the two accent swatches, secondary color persistence with legacy profiles, narrow keyboard-accessible tabs, translator controls, documentation headings, icons, offline descriptions and the Device Uplink watermark and button. The ADB action only copies text. Native window chrome, glyph edges, animation timing, clock values and unavailable offline services still differ from Electron. A lower image error alone cannot establish identical visuals.

## Interaction and behavior

[Pointer](perf/pointer20.log), [utility](perf/utility31.log) and [module](perf/module31.log) checks passed. [Release tests](perf/all31.log) passed all 39 including the history workload. Formatting and [strict Clippy](perf/clippy31.log) passed.

Rust Anything recorded, built, replayed, compared and verified the deterministic helpers in isolation. [Utility](perf/behavior30/utility/gate.log) and [module](perf/behavior30/modules/gate.log) checks covered 75 recorded, 297 fresh and 272 perturbed inputs. See the [utility diff](perf/behavior30/utility/diff.log) and [module diff](perf/behavior30/modules/diff.log). Rendering and GPU tests are separate.

## Frame pacing and input

On Intel UHD 630 at 75 Hz using DX12, [initial callbacks](perf/timing31.txt) included a 60.643 ms gap. [Initial presentation](perf/presentation31.txt) cleared the 99% target in only one of three trials (94.108%, 99.600%, 92.952%). Sampling missed some presentation IDs. The trace cannot distinguish every missed observation from a late frame.

[Three fresh release runs](perf/timing36.txt) on the same executable recorded 99.623%, 99.778% and 99.668% in budget. The longest callback interval was 45.625 ms. [Separate DXGI measurements](perf/presentation36.txt) across 4,498 refresh periods per run gave one-refresh lower bounds of 99.466%, 99.667% and 99.222%. Consecutive presentation IDs were at most three refreshes apart (40 ms). One five-refresh interval (66.7 ms) spans two IDs with the middle sample missing. Individual timing there is unknown. [Diagnostic callbacks](perf/stats-callbacks36.txt) also cleared 99%. The earlier misses did not repeat in this set. The cause of intermittent delays remains uncertain.

[Input response](perf/latency35.txt) matched 120 of 120 synthetic events. Typing, scrolling, dragging and switching had p95 times of 41.793, 27.021, 27.695 and 28.034 ms respectively. The maximum was 46.103 ms. These exclude physical device latency and panel scanout.

## Endurance

The [installed revision 20 rerun](perf/release36.txt) completed 349 cycles in 1,804.42 seconds, including 1,396 resizes, 349 restores, 70 overlay cycles, 630 rapid actions and 70 terminal bursts. The executable matched the packaged and release hashes. The interrupted trial was excluded.

| Five-minute window | 1 | 2 | 3 | 4 | 5 | 6 |
|---|---:|---:|---:|---:|---:|---:|
| Median private memory (MiB) | 95.344 | 96.000 | 96.035 | 96.164 | 96.426 | 96.551 |
| Median GPU shared (MiB) | 70.34 | 70.34 | 70.34 | 70.34 | 70.34 | 70.34 |
| Median handles | 403 | 403 | 403 | 403 | 403 | 403 |

Private memory started at 101.785 MiB and ended at 96.555 MiB. The window medians rose 1.207 MiB, similar to revision 17 (+1.246 MiB). This run cannot establish a long-term plateau. The [Vulkan investigation](perf/vulkan-accounting.md) separately found that the Windows shared usage counter stayed elevated after object release while kernel commitments remained bounded.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot20. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages20.log) before extraction. Extract pilot-20.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot20/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-20
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-20
~~~




