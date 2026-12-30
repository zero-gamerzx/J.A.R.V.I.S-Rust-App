# Phase 6A · Revision 17 single-monitor pilot

Electron remains the default. The native Windows package is an unsigned, isolated DX12 pilot. Visual acceptance and explicit cutover approval remain open. Single-monitor validation uses the Intel UHD 630 at 1920 × 1080 and 75 Hz. No additional display is required for this scope.

[Interactive comparison](perf/review26.html) · [All 29 pairs](perf/visual26.md) · [Changes by screen](perf/changes26.md) · [Package hashes](perf/packages17.log) · [Revision 15](revision15.md)

## Visual review

Average error fell 15.5%, from 7.050 to 5.959 per RGB channel out of 255. Each screen has equal weight. Twenty-eight matched screens improved. Overlay error stayed at 1.156. All 522 captures passed dimension and file checks. The [viewer test](perf/viewer-test26.cjs) checked all links and four comparison modes. [Overlay alpha and compositing](perf/overlay26.txt) passed on three backgrounds in each theme.

The updated header uses bold monospace tabs, a local Windows clock and fixed clock text only during screenshot capture. Settings and Modules use the project’s Remix icons, distinct title and description styles, and tinted selection states. Module descriptions now match the offline Electron copy. The shader reduces the white wash outside the dashboard. Gallery and Task Manager have separate surface adjustments. Device Uplink now places icons inside the IP address and port fields.

The first [Device Uplink comparison](perf/visual25.md) showed an error of 10.140. Moving the icons inside the fields lowered it to 8.989. The button starts at y=535 in the 1280 × 800 capture and y=538 in Electron. The other largest differences are Digital Documentation (8.942), Appearance (8.775) and Translator (8.741). Text rasterization, spacing, icon shapes, animation frames and background compositing still differ. The pilot identifies sample content and unavailable services, including device access, speech and network operations. The API fields remain sample-only and the vault stays locked.

Only 29 pairs have matched Electron images. The minimum, fixture, wide and simulated 125%, 150% and 200% runs cover three themes. File integrity at those sizes does not demonstrate pixel parity across all scales or a physical mixed-monitor transition.

## Behavior and installation

[Release tests](perf/test26.log) passed 36 active tests with one ignored. Formatting and [strict Clippy](perf/clippy26.log) passed. Rust Anything replayed existing independent recordings for unchanged logic. [Utility diff](perf/diff23.log) and [verification](perf/gate23.log) matched 65 recorded, 148 fresh and 150 perturbed inputs. [Module diff](perf/modules24.log) and [verification](perf/gate24.log) matched 10 recorded, 149 fresh and 122 perturbed inputs. These checks cover deterministic helpers. UI rendering and presentation have separate evidence.

[Utility](perf/utility26.log), [module](perf/module26.log) and [pointer](perf/pointer17.log) interaction checks passed. [Lifecycle](perf/lifecycle17.log), [bounds](perf/bounds17.log) and [network-isolated launch](perf/offline17.log) covered clean install, upgrade, profile preservation, downgrade rejection, restart, uninstall and isolated Electron fallback.

## Timing and response

Three 60-second [release callback runs](perf/timing26.txt) measured 99.712%, 99.734% and 99.778% within 14.67 ms. Worst gap was 25.210 ms. No callback exceeded 50 ms.

A [separate diagnostic build](perf/diagnostic26.log) recorded [DXGI presentation statistics](perf/presentation26.txt) on a worker thread. Three foreground runs measured one-refresh lower bounds of 99.555%, 99.555% and 99.600% over 4,498 refresh periods each. The longest observed interval was three refreshes, about 40 ms. The [analysis](perf/stats14.py) verifies a single initial disjoint reading per trace. The shipping executable excludes the sampler.

The first [input run](perf/latency26.txt) missed typing and drag observations after the Modules layout changed. The [harness](../../apps/desktop-rust/pilot/display.ps1) now targets the updated counter and slider. The [analyzer](perf/display.py) rejects incomplete observations. The [negative test](perf/negative26.log) verified this on the original recordings. The [complete rerun](perf/latency27.txt) matched all 120 synthetic events.

| Action | p95 ms | Worst ms |
|---|---:|---:|
| Typing | 34.649 | 36.987 |
| Scroll | 27.338 | 27.732 |
| Drag | 27.077 | 27.103 |
| Switch | 40.385 | 53.708 |

These measurements cover posted input through a visible desktop region change. They exclude physical input-device and panel latency.

## Endurance

The [installed revision 17 test](perf/release17.txt) ran for 1,802.829 seconds across 349 cycles with 1,396 resizes, 349 restores, 70 overlay cycles, 630 rapid actions and 70 terminal bursts. The installed executable hash matched the package. Median shared GPU memory was 70.867 MiB and median handle count was 403 in all six five-minute windows. Private memory started at 102.148 MiB and finished at 96.891 MiB. Its five-minute medians were 95.418, 96.254, 96.320, 96.375, 96.422 and 96.664 MiB. That upward drift of 1.246 MiB merits monitoring. This trial cannot establish zero long-term growth. [Earlier Vulkan accounting](perf/vulkan-accounting.md) remains separate from the DX12 pilot.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot17. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages17.log) before extraction. Extract pilot-17.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot17/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-17
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-17
~~~




