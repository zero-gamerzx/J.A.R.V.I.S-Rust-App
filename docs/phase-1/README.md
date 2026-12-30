# Phase 1 · Native rendering decision

Phase 1 approved and archived. [Phase 2](../phase-2/README.md) approved. [Phase 3](../phase-3/README.md) awaits review.

[Latest validation and rollback](refine16/REPORT.md) · [Compact review](refine16/compact-review.png) · [Wide review](refine16/wide-review.png) · [Previous run](verify15/HANDOFF.md)

15 December 2026 · Prototype available for review · Phase 2 on hold

[Compare Electron and Rust](index.html) · [Run the prototype](../../apps/desktop-rust/README.md) · [Measurements](results.txt) · [Test output](tests.txt)

## Aligned dashboard · 15 December

The [viewer](index.html) opens the aligned version. The Rust shader uses Electron’s five gradient stops, animated lights and area-based particle layers. The wide dashboard now has metric icons and watermarks, TX/RX rows, transcript controls and corrected lower margins. Several icons are Remix substitutes. Particle links, typography, glass blur and the central sphere remain approximate. The attachment glyph is decorative in this prototype.

| DirectX 12 capture | Previous mean RGB channel error | Aligned error | Pixels with any channel off by more than 24 |
| --- | ---: | ---: | ---: |
| 900 × 670 | 6.74 | 6.11 | 5.86% |
| 1920 × 1032 | 6.66 | 5.60 | 4.64% |

Errors are absolute differences on a 0–255 scale against Phase 0. The [intermediate pass](pass3/results.txt) measured 5.99 wide before the spacing adjustment. The compact layout was unchanged between these two passes. Comparing the two compact captures directly gave mean differences of 0.088 on DX12 and 0.049 on Vulkan. The images vary slightly between runs.

The [aligned trial](aligned/results.txt) ran for 15 seconds per backend after warmup on Intel UHD 630. Both averaged 74.98 redraw notifications/s with no gaps above 50 ms. DX12 and Vulkan p95 intervals were 14.13 and 14.34 ms respectively. Their p95 synthetic key-to-desktop-pixel times were 14.08 and 14.30 ms across 20 samples each. These short runs cannot establish physical frame delivery or zero lag. The input probe still found zero UI Automation descendants. Phase 2 awaits approval.

## Earlier refined trial · 15 December

**Use the paced DirectX 12 preview for review.** The [launcher](../../apps/desktop-rust/preview.ps1) runs the native application with compositor pacing and a no-vsync presentation request. Use `./preview.ps1 -Wide` in PowerShell 7.4+ from apps/desktop-rust. Vulkan is also viable. The differences between these trials are small enough that neither establishes a definitive winner.

The animation thread waits for Windows desktop composition while the input thread stays responsive. A bounded channel discards stale ticks. The probe recorded redraw notifications separately. Each backend ran for 60 seconds after warmup at 1920 × 1032 on Intel UHD 630. Input trials sampled 20 synthetic F8 changes per backend at 1280 × 800. [Computed results](refined.txt) and [reproduction commands](../../apps/desktop-rust/README.md) are included.

| Backend | Redraws/s | p95 interval | Longest gap | Within 1.1 periods at 75 Hz | p95 key to desktop pixel |
| --- | ---: | ---: | ---: | ---: | ---: |
| [DirectX 12](dx12-wide-no_vsync-paced.csv) | 74.97 | 14.06 ms | 16.34 ms | 99.40% | [13.90 ms](dx12-input-no_vsync-paced.csv) |
| [Vulkan](vulkan-wide-no_vsync-paced.csv) | 74.97 | 14.02 ms | 16.06 ms | 99.33% | [15.02 ms](vulkan-input-no_vsync-paced.csv) |

No interval exceeded 50 ms in these two trials. The 75 Hz calculation uses the observed compositor cadence. The Windows adapter report rounded to 74 Hz. Redraw notifications and screen polling cannot verify actual presentation, physical latency or absence of tearing. Earlier stalls remain unexplained. More repetitions and hardware checks are needed before release.

### Visual changes

Select Refined in the [comparison viewer](index.html) for this earlier trial. Switch between Original and Refined while keeping Electron on the left. The shader now distributes green and blue light differently, adds central glow and adjusts the ring tilt. The header, icon spacing, compute controls and telemetry bars were revised. Differences in the particle field, timing, personalizations, font rendering, glass blur and placeholder panels remain visible.

| DirectX 12 comparison | Original mean absolute RGB channel error | Refined | Pixels over 24 levels in any channel |
| --- | ---: | ---: | ---: |
| 900 × 670 | 8.82 | 6.74 | 7.41% → 6.76% |
| 1920 × 1032 | 7.71 | 6.66 | 5.80% → 5.47% |

These whole-image measurements use independent animation snapshots and a 0–255 scale. They do not establish visual parity.

### Text entry and accessibility

The previous missing-text finding was a capture issue in this test. The [live crop](caret-live.png) shows abc after inserting b in the middle of ac, followed by def in the multiline field after Tab. The [stored values](caret.result) match. The offscreen [Iced screenshot](caret.png) omits the editor glyphs even though the live window shows them. Use live validation for this widget.

F4 opens a Windows-only control comparison. [The accessibility probe](accessibility.txt) found two native edit controls. Microsoft Active Accessibility exposed the names Single line and Multiline and successfully wrote and read the test values, including Bengali and Japanese with a line break. UI Automation ValuePattern was unavailable. The original Iced text page still exposes zero descendants in this test. The native fields are a separate experimental surface. They do not make the entire HUD accessible.

**Review status** — Keep Phase 2 on hold. Verify screen-reader navigation, IME composition, mixed DPI, real presented-frame timing and remaining visual differences before final toolkit acceptance. No changes were made to Electron or its data.

## Original trial · historical results

Keep wgpu and WGSL for the animated HUD. Retain Iced as a prototype candidate. Do not commit the full desktop UI to it until the accessibility, text editing and visual differences below are resolved. DirectX 12 with synchronization is the better of the two synchronized input samples. Both missed the 50 ms input target. Vulkan with synchronization disabled is the strongest latency candidate for a follow-up test with a frame cap and tearing checks. The measurements do not justify an uncapped production default.

## Measurements

Windows, Intel UHD Graphics 630, local release build, same monitor and 100% scaling. The requested backend and actual adapter were logged separately. Each final 1920 × 1032 trial discarded three seconds of startup and recorded roughly 15 seconds of Iced redraw requests. Captures were taken after measurement. Input trials used the 1280 × 800 dashboard, 20 synthetic F8 presses and a desktop pixel read at a fixed indicator. Times include polling and compositor overhead. The script does not measure physical input hardware or display scanout.

| Backend | Sync | Redraws/s | p95 interval | Longest interval | p95 key to pixel |
| --- | --- | ---: | ---: | ---: | ---: |
| [DirectX 12](dx12-wide.csv) | On | 74.98 | 13.65 ms | 14.66 ms | [80.03 ms](dx12-input-vsync.csv) |
| [Vulkan](vulkan-wide.csv) | On | 74.99 | 14.24 ms | 16.72 ms | [146.53 ms](vulkan-input-vsync.csv) |
| [DirectX 12](dx12-wide-no_vsync.csv) | Off | 227.90 | 5.94 ms | 43.89 ms | [42.00 ms](dx12-input-no_vsync.csv) |
| [Vulkan](vulkan-wide-no_vsync.csv) | Off | 315.79 | 5.97 ms | 7.82 ms | [21.40 ms](vulkan-input-no_vsync.csv) |

Redraw requests can exceed the monitor refresh rate. They cannot establish displayed FPS. The Electron reference recorded 46.94 and 49.21 animation callbacks per second with different instrumentation and a more complete UI. No speedup ratio is warranted.

Earlier 1920 × 1030 synchronized trials included one [266 ms DirectX gap](dx12-initial.csv) and one [197 ms Vulkan gap](vulkan-initial.csv). Neither recurred on the [DirectX repeat](dx12-1030-repeat.csv), [Vulkan repeat](vulkan-1030-repeat.csv) or final full-size runs. Cause unresolved. The final runs use the actual reference PNG height, correcting the Phase 0 report. These short trials do not satisfy sustained release testing.

## Visual findings

The core uses 2,600 jittered Fibonacci points, two idle orbits, the source camera distance, field of view and radii, with time-dependent perspective projection in WGSL. A second pass corrected the dark background, adjusted point density and glow appearance, and reused the original Remix icons. The reference and Rust scenes have independent particle seeds and clocks. The split viewer supports compact and maximized comparisons.

Mean absolute channel error was 8.82/255 at 900 × 670 and 7.71/255 at 1920 × 1032. At least one channel differed by more than 24 levels in 7.41% of compact pixels and approximately 5.8% of full-size pixels. This threshold describes differences only. It is not an acceptance tolerance. Visible differences include network distribution, orbit angle, backdrop blur, title and tab spacing, font metrics, telemetry cards and transcript controls. The native panels use translucency and attenuated background particles. Exact blur and typography remain open. Other HUD modes and full tab behavior belong to later phases.

## Interaction evidence

- [Text comparison](dx12-type.png) and [caret capture](caret.png) exercise Iced single-line and multiline widgets. Bengali, Japanese and Arabic samples rendered. The synthetic sequence typed ac, moved left and inserted b, producing abc. Tab highlighted the editor. The subsequent def was absent from the capture. Treat multiline editing as unresolved. No live IME composition or language-specific shaping review was completed.
- [Windows UI Automation](caret.txt) returned zero descendants in the text view and the dashboard probe. Screen-reader access is unproven. Test an accessible native text control and compare it with Iced before accepting the toolkit.
- The [transparent overlay](dx12-overlay.png) resized from 360 × 300 to 420 × 350 and its PNG has transparent corners. Only one display was connected. Cross-monitor movement and mixed DPI remain unverified.
- The [terminal](dx12-terminal.png) is an 80-row scrollable monospace fixture. The [map](dx12-map.png) is a local grid and route with drag and wheel handling. Unit tests cover pan and zoom bounds, Unicode transcript state and focus reset. These do not establish terminal emulation, geographic tile rendering or live scrolling performance.
- The [speech probe](speech.txt) synthesized 93,234 bytes in memory through Windows SAPI. Two voices and one recognizer were available. No playback, recording, camera or screen capture service was enabled. Actual recognition and media integration remain untested.
- Release build, formatting, strict Clippy and three tests passed. All captured PNGs decoded. The isolated Cargo project and measurement scripts are under apps/desktop-rust. The Electron application and its launch path are unchanged.

## Original review boundary

The renderer is promising. The visual and input targets remain open. Keep the next iteration inside Phase 1 for accessible text entry, synchronized input latency, presented-frame traces and fixed-time visual comparison. No release switch or Phase 2 work is authorized.
