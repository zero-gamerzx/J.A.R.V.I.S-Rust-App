# Phase 6A · Revision 12 validation

**Phase 6B is blocked.** Only one 1920 × 1080 monitor was available. Physical mixed-DPI transitions and additional hardware coverage remain unverified. Visual differences still require review. Electron remains the default. The unsigned DX12 pilot used isolated profiles.

[Interactive visual review](perf/review15.html) · [29 screen comparisons](perf/visual15.md) · [Package hashes](perf/packages12.log) · [Previous revision](revision11.md)

[Appearance follow-up and single-monitor validation](perf/appearance16.md) · [Updated visual review](perf/review16.html)

## Scaling and appearance

Restoring from the overlay previously applied simulated scaling again to the native client size. At 200% the third theme requested a 15360 × 8256 surface and [crashed](../phase-5/validation14/200.stderr). Restore now accounts for Windows DPI and the additional UI scale exactly once. A regression test repeats ten restores for each of 16 DPI and UI scale combinations. The [new matrix](perf/check15.log) verified dimensions and PNG integrity for 522 images across 29 screens, three themes and six configurations. These include the minimum size, 1280 × 800, 1920 × 1032 and simulated 125%, 150% and 200%. The 200% dashboard holds at 3840 × 2064 across themes.

The Device Uplink form, setup instructions and column widths now follow the reference more closely. Mean channel error fell from [18.269](perf/visual14.md) to [9.935](perf/visual15.md) out of 255. The panel remains offline. The command is displayed only. The [overlay alpha checks](perf/overlay15.txt) passed. The remaining differences include navigation, typography, icons and offline content. Settings Appearance has the largest error at 12.930. The comparison viewer includes side-by-side, overlay and difference modes. Its [logic test](perf/viewer-test15.cjs) checks all 522 image paths. The 29 reference pairs use the Matrix theme at matched sizes. No exact match is claimed for the full matrix.

## Per-window presentation

A separate [DX12 diagnostic build](../../apps/desktop-rust/pilot/build-stats.ps1) sampled the swapchain on a worker thread. The shipping executable contains no DXGI sampler. Each 60-second foreground mixed trial ran at 1920 × 1032 on Intel UHD 630. The [analysis](perf/stats14.py) uses the final 60 seconds of recorded QPC time at 10 MHz. The first disjoint reading preceded valid statistics in each trace. No later query errors occurred. Each span covers 4,498 refresh intervals. Only successive observations exactly one refresh apart count toward the numerator. Longer gaps count against the result even when sampling may have skipped a presentation.

| Trial | Adjacent refresh lower bound | Longest observed gap |
| --- | ---: | ---: |
| [1](../phase-5/stats15-1/dx12-wide-no_vsync-paced.dxgi) | 99.622% | 3 refreshes |
| [2](../phase-5/stats15-2/dx12-wide-no_vsync-paced.dxgi) | 99.644% | 2 refreshes |
| [3](../phase-5/stats15-3/dx12-wide-no_vsync-paced.dxgi) | 99.511% | 3 refreshes |

[Summary](perf/presentation15.txt). At 75 Hz three refreshes take approximately 40 ms. Earlier [desktop capture](perf/display14.txt) combined frames. Synchronous statistics queries [stalled the render thread](perf/stats14-2.log). The asynchronous diagnostic avoids that blocking operation. These observations measure the swapchain. Optical panel timing remains unmeasured.

## Input to desktop response

The [input harness](../../apps/desktop-rust/pilot/display.ps1) used the release executable. Synthetic events targeted only its foreground window. The [observer](../../apps/desktop-rust/pilot/vk-probe/src/bin/display.rs) recorded DXGI desktop presentation timestamps and the number of changed pixels in the relevant control. It did not save desktop images. The [analysis](perf/display.py) matched the first visible region change within 280 ms after posting each event. The workload used fixed animation poses. Combined frames can delay observation. Results exclude physical input-device latency and panel scanout.

| Action | Observed samples | p95 ms | Worst ms |
| --- | ---: | ---: | ---: |
| Text entry and backspace | 30/30 | 38.905 | 47.138 |
| Wheel scrolling | 30/30 | 26.880 | 31.654 |
| Slider dragging | 30/30 | 39.817 | 49.535 |
| Switching views | 30/30 | 39.834 | 44.361 |

[All four p95 values](perf/latency15.txt) were under 50 ms.

## Installed validation

[Release tests](perf/tests15.log) passed 36 active cases with one ignored. [Clippy](perf/clippy15.log), [installer lifecycle](perf/lifecycle12.log), [bounds](perf/bounds12.log), [offline launch](perf/offline12.log) and [pointer checks](perf/pointer12.log) passed. [Three mixed callback traces](perf/timing12.txt) exceeded 99% with a 35.055 ms peak. [Shader timestamps](perf/animation12.txt) advanced throughout. The [installed endurance run](perf/release12.txt) lasted 1,801.644 seconds with 1,384 resizes, 346 restores and 70 overlay cycles. Private memory ended at 92.812 MiB and median shared GPU memory held at 68.805 MiB for the last 25 minutes. The [earlier Vulkan accounting investigation](perf/vulkan-accounting.md) used revision 11.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot12. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages12.log) before extraction. Extract pilot-12.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot12/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-12
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-12
~~~



