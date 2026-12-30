# Phase 0 · Electron reference report

14 December 2026 · Windows desktop · Approved 15 December 2026

[Browse the reference gallery](index.html) · [Build and test output](verification.txt) · [Screen and style inventory](reference/inventory.json) · [Extra interactions](extras/inventory.json)

## Decision for review

Use this machine as the first comparison device. Aim for a steady 60 Hz workload before claiming higher refresh support. Preserve the current appearance at full quality. Keep the clipped small-window navigation as a documented existing issue and review any change to its layout separately. The measurements below do not establish that Rust will be faster.

## Build and environment

- Git base ac300c994a05e69811b645cb41b245382767d22d. The working tree already had extensive changes, including untracked Electron entry points. [Initial status](tree.txt) and [file hashes](source-sha256.txt) identify the input. The commit alone cannot reconstruct this build.
- Windows 11 Home Single Language build 26100, Core i3-10105, 8 logical processors, 15.74 GiB OS-visible RAM, Intel UHD 630 driver 31.0.101.2140, Ultimate Performance. Display 1920 × 1080 at 100% scaling, Windows reported 74 Hz. Maximized client 1920 × 1032, corrected during Phase 1 from the recorded PNG and inventory. The background canvas is 1918 × 1030.
- Node 26.13.1, Electron 40.10.2, Vite 8.1.5 production bundle. Type checking and both Electron syntax checks passed. Vitest passed 26/26 in one holographic lifecycle suite. This suite does not cover complete UI behavior. Build passed with a plugin timing advisory.
- The capture harness runs the existing main process and preload with an isolated temporary profile. It loads the production dist bundle and drives DOM controls. No user profile import, source changes or Rust work. The build refreshed generated dist files.

## Maximized dashboard observations

Two visible, always-on-top runs in fresh processes. Default theme, standby, no input, no screenshots during sampling. Raw [first sample](reference/metrics.json) and [second sample](repeat/metrics.json) include callback timestamps in ms and one-second rows of PID, process type, CPU percent and working set in KiB.

| Measure | Run 1 | Run 2 |
| --- | ---: | ---: |
| Sample duration | 15.02 s | 15.02 s |
| Animation callbacks per second | 46.94 | 49.21 |
| 95th percentile callback interval | 27.0 ms | 26.9 ms |
| Longest callback interval | 40.2 ms | 133.4 ms |
| Intervals above 50 ms | 0 | 1 |
| Mean summed Electron process CPU | 20.59% | 20.71% |
| Mean summed working sets | 584.76 MiB | 550.35 MiB |
| GPU 3D engine utilization | 76.71% | 75.71% |

CPU and RAM use 14 samples per run. Shared pages may count more than once. GPU means use nine positive Windows 3D counter readings per run filtered to app PIDs ([first](reference/gpu.csv), [second](repeat/gpu.csv)). This does not measure total adapter utilization. The first hidden-window attempt stalled and was excluded. Background apps were uncontrolled. Callback cadence is a proxy, not displayed FPS. The single long gap needs a trace before attributing it to the app. No bottleneck has been isolated.

## Visual contract

The root renders a particle canvas behind the title bar, tab layout and event widgets. Dashboard uses Sphere → HolographicCoreScene with procedural textures, animated rings, point geometry and additive glow. Source requests DPR 1–1.5, antialiasing off. Maximized canvas buffers were 1918 × 1030 and 557 × 557. Keep overlap, color falloff, text wrapping, depth and parallax in comparisons.

| Preset | Primary | Secondary | Background |
| --- | --- | --- | --- |
| JARVIS Matrix | #10b981 | #06b6d4 | #050505 |
| Sarvam AI | #e67e22 | #3498db | #0a0a0f |
| Midnight Frost | #e2e8f0 | #64748b | #000000 |

Default glass blur 16 px, vibrant glow, particles and grid on. System sans text, monospace navigation at weight 700, 12 px / 16 px line height, 6 × 16 px padding, 6 px radius, 8 px gaps. Header height 56 px with 24 px horizontal inset. Tab glow uses spring stiffness 400 and damping 30. Inventory JSON records sampled computed button styles, x positions, widths, canvas dimensions and screen text excerpts.

At [900 × 670](reference/default.png) Phone extends from x=863 to 950 and Settings begins at x=958. At [400 × 620](reference/minimum.png) the tab strip is hidden. The maximized layout exposes the complete strip. Synthetic button clicks do not prove pointer reachability at smaller sizes.

## Repeatability

The [comparison](comparison.txt) covers 42 named captures per pass. Some first attempts captured outgoing tabs. The second visual sequence was recaptured separately with longer waits and background throttling disabled during navigation. The timing samples were retained from the original visible runs. Both final inventories agree on viewport sizes, button labels, x positions, widths, sampled button styles and text excerpts after removing the clock. This is a structural comparison. It cannot establish pixel equality.

At 400 × 620 the core canvas measured 329 × 361 and 329 × 334 after resize. Keep both [first](reference/minimum.png) and [second](repeat/minimum.png) examples. Check the settled size after resize before choosing an authoritative frame. All other recorded canvas dimensions matched. The gallery includes 41 main captures, 20 supplemental states and eight motion samples. It omits the redundant final settings capture.

## Screen checklist for the native build

| Surface | Replay and compare |
| --- | --- |
| Window | Minimize, maximize, restore, drag, close/reopen, F11, always-on-top and off-screen recovery. Compare the three captured sizes. |
| Dashboard | Switch local/cloud/adaptive, open model and reasoning selectors, enter Focus, Escape, open camera/screen chooser, inspect transcript and attachment controls. |
| HUD | Keys 1–9, 0 and minus request Idle, Listening, Thinking, Speaking, Web Search, Deep Research, Coding, Vision Scan, Memory Sync, Executing Tool and Alert. Compare ring speed, particles and color. Keys label requested states. No internal state assertion. |
| Chat | Normal, Code and Cowork. Toggle Files, Terminal and Activity. Check empty history, typing, panel resizing where available, Enter/Space file activation and scroll restoration. |
| Modules | Text-to-Speech, Speech-to-Text, Translator and Digital Documentation. Compare switching, inputs, presets, empty states and disabled controls. |
| Task Manager | Processes, Performance, Startup Apps, Users, Details and Services. Compare search, empty lists, headers and chart placeholders. |
| Apps, Notes, Gallery | Index/search, note create/cancel, gallery empty state. With fixture content check selection, arrow keys and Escape. |
| Phone and Terminal | History and manual connection form. Compare terminal grid, tab creation, close and shell dropdown without executing commands. |
| Settings | General, Appearance, AI Parameters, Behaviors, API Keys, Permissions, Security, About. Compare the three presets, custom theme, tab visibility and restart persistence. |
| Event widgets | Compare show-weather, show-stock, show-emails, image-gen loading/error, wormhole-opened and map-update with synthetic data. Test close, map-route and wormhole-closed separately. Map tiles blocked for the offline sample. |
| Common components | Title bar, custom selects, confirmation modal, loading skeleton, file explorer and activity feed. Check focus, hover, selection, empty, long-text and interrupted transitions where applicable. |

The checklist includes replay cases beyond the captured examples. Blank or inactive services are part of the reference. IndexRoot has empty mic, system and vision handlers. Chat send, phone connect, process kill, several settings actions, speech and translation have stub handlers. The terminal selector does not establish a working shell. The Electron overlay channel always sends false. MiniOverlay and the standalone ArcReactor have no demonstrated entry path. Do not silently activate these during a visual migration.

## Storage, boundaries and assets

- Preserve window-state.json bounds and maximize flag, minimum 400 × 620 and 48 px visibility check. Keep the preload window-control allowlist, sandbox and isolation, denied permissions, navigation and popups.
- Inspect versioned JSON under jarvis-settings-storage and jarvis-workspace-storage using synthetic data before import. Preserve theme, hidden tabs, model preferences, project path and panels. Phone reads jarvis_adb_ip and jarvis_adb_port. No live keys or user data needed.
- Inventory includes 40 TSX files, 15 TS files, two Electron CJS files, one CSS file, icons, PNG/JPEG imagery and SVG. No bundled font file found under apps/desktop. Repository license alone does not verify redistribution of third-party artwork, fonts, icon libraries or map tiles. Asset provenance remains open.

## Acceptance and limits

Use the [migration plan](../../RUST-UI-MIGRATION.md) release criteria. Require zero unexplained visual changes. Compare static layers separately from random particles, clock, shader time, caret and transitions. The eight Thinking images are timestamped samples, too sparse to judge smoothness. For precise parity, freeze random inputs and animation time in a separate fixture and compare matching frames. Keep this production baseline unchanged.

Before any performance claim, collect presented frames, input-to-visible latency, cold startup, idle and sustained load on minimum and typical hardware. Run three 60-second trials per workload, 30-minute stability checks and 100/125/150/200% DPI tests. Proposed limits are 99% within 1.1 refresh periods, no app-caused stalls over 50 ms and p95 input below 50 ms. High refresh, alternate DPI, multiple monitors, live services, exhaustive hover/error states and rollback were not verified in this pass.

## Reproduce

From the repository root, run npm run typecheck, npm test and npm run build. Run docs/phase-0/run.ps1 in PowerShell for both main passes, then launch node_modules/electron/dist/electron.exe with docs/phase-0/capture.cjs --extras. The capture window temporarily stays on top. Run node docs/phase-0/compare.cjs and node docs/phase-0/gallery.cjs. These commands overwrite evidence in place, so use a copy for new comparisons. The --repeat --screens options repeat only the second visual sequence while retaining timing data. No application rollback is required.
