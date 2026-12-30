# J.A.R.V.I.S. native Rust UI migration

See [native verification](docs/native-parity/README.md) for the updated Windows build, offline dependencies and remaining differences. Its [checksums](docs/native-parity/SHA256SUMS.txt) supersede the original Phase 6C package hash.

## Approval workflow

**Current status — Phase 6C completed with explicit user authorization. The active project builds and launches native Rust. [Release, checks and recovery](docs/phase-6c/README.md) document Electron retirement and the retained backups. [Pilot limitations](docs/phase-6a/README.md) remain recorded.**

1. Start only the named phase. The first instruction is `Start Phase 0`.
2. Complete its scope, run its checks and stop. Share a review report with changed files, how to run the build, screenshots or recordings where applicable, measured results versus targets, failed or skipped checks, known differences and rollback steps.
3. If checks fail, correct and retest within the current scope. Flag unresolved blockers. Never treat missing evidence as a pass.
4. Record the user's decision and evidence location in the table. `Revise Phase 1 — fix ring glow` keeps work in Phase 1. `Approve Phase 1` accepts the result and pauses. `Approve Phase 1 and start Phase 2` authorizes exactly one next phase. Equivalent plain language works.
5. Each row is a separate stop. Silence, passing tests and approval of this plan never authorize later work. Keep Electron runnable until the retirement decision.

| Phase | Review before proceeding | Status | Evidence and decision |
| --- | --- | --- | --- |
| 0 | Electron reference pack, hardware and proposed targets | Approved | [Report](docs/phase-0/README.md) · [Gallery](docs/phase-0/index.html) · User approved 15 December 2026 |
| 1 | Side-by-side prototype, timing traces and renderer choice | Approved | [Final measurements and remaining risks](docs/phase-1/refine16/REPORT.md) · User accepted Phase 1 without further refinement on 16 December 2026 |
| 2 | Native shell, overlay, DPI and keyboard demo | Approved | [Native shell and validation](docs/phase-2/README.md) · Accepted with direction to proceed on 16 December 2026 |
| 3 | Full animated HUD and widget comparison | Approved with open findings | [HUD and validation](docs/phase-3/README.md) · [Visual review](docs/phase-3/review.html) · Authorized 16 December 2026 |
| 4A | Utility screens and settings | Approved | [Report](docs/phase-4a/README.md) · [Comparison](docs/phase-4a/review.html) · User directed Phase 4 to proceed |
| 4B | Chat and workspaces | Approved | [Report](docs/phase-4b/README.md) · [Comparison](docs/phase-4b/review.jpg) |
| 4C | File explorer, activity feed and terminal | Approved | [Report](docs/phase-4c/README.md) · [Comparison](docs/phase-4c/review/review.jpg) |
| 4D | Modules and remaining feature inventory | Approved | [Report](docs/phase-4d/README.md) · [Comparison](docs/phase-4d/review.html) |
| 5 | Data recovery rehearsal and full regression results | Blocked for cutover | [Report](docs/phase-5/README.md) · [Recovery](docs/phase-5/RECOVERY.md) · [Screen review](docs/phase-5/review.html) |
| 6A | Side-by-side installer and pilot results | Revision 31 single-monitor pilot reviewed before switch | [Report](docs/phase-6a/README.md) / [Performance](docs/phase-6a/perf/README.md) |
| 6B | Switch to Rust as default and verify rollback | User authorized replacement, verified on Windows | [Report](docs/phase-6b/README.md) |
| 6C | Optional removal of Electron after explicit authorization | Authorized and completed, recovery tested | [Report](docs/phase-6c/README.md) |

## Target and scope

Assume Windows first and a final desktop build with Rust rendering every screen, no Electron, React or embedded browser required. Keep the current app runnable alongside the Rust build throughout development. A Rust host retaining the React UI would reduce initial visual risk but leave the UI rewrite outstanding.

Prototype Iced for desktop controls and [wgpu](https://wgpu.rs/) with WGSL shaders for custom GPU effects. Confirm the stack at the Phase 1 review. Prefer existing controls with custom styling where they pass comparison. Avoid writing a text editor, terminal emulator or map engine from scratch.

## Release criteria

These are proposed targets to validate on real hardware. Record the minimum supported PC, GPU, driver, display refresh, Windows version and power mode before setting the release bar.

| Area | Evidence required |
| --- | --- |
| Appearance | Compare identical fixtures at 100%, 125%, 150% and 200% scaling, minimum window size, maximized and overlay. Check all themes. Require matching text wraps, bounds, clipping, glow and transparency. Review every differing region with an overlay and a difference image. Document any accepted rasterization variance. |
| Motion | Freeze clocks and random seeds for frame comparisons at start, midpoint and end. Review real-time recordings for easing, trails, flicker, depth and transitions interrupted by input. |
| Smoothness | In three 60-second release runs per workload, target at least 99% of presented frame intervals within 1.1 refresh periods and no app-caused stall over 50 ms. One period is 16.67 ms at 60 Hz and 8.33 ms at 120 Hz. Test each claimed refresh rate separately. |
| Input | Target p95 input-to-visible-response under 50 ms during typing, dragging, scrolling and switching views. Measure presentation timestamps or high-speed video. Record cold startup separately. |
| Stability | Repeat navigation, overlay toggles, resize and minimize/restore for 30 minutes. Require no crashes, stale frames, accumulating listeners or sustained growth in live GPU resources. Compare idle CPU, GPU and memory with Electron. |

Run both builds on the same machine with the same content. Pair automated checks with human review. A passing average FPS or image similarity score alone cannot clear a phase.

## Phase 0 — Establish the reference

1. Record the exact working tree, including local edits, and run npm run typecheck, npm test and npm run build. Log existing failures separately.
2. Trace App.tsx → IndexRoot.tsx → layouts/jarvis-layout.tsx under apps/desktop/src. Build a checklist of reachable screens, widgets, dialogs, keyboard shortcuts and window states. Mark dormant components and placeholders separately. IndexRoot currently has empty mic and vision handlers. Preserve their current behavior.
3. Capture reference images, videos and frame timings with fixed data, fonts, theme, time and assets. Include hover, focus, selection, empty, loading, error and long-content states. Use synthetic chat and personal data.
4. Record the window behavior in electron/main.cjs and preload.cjs and the storage formats used by settings, workspace and phone. Inventory asset and font redistribution rights.

**Exit** — A second baseline run reproduces the captures and identifies any nondeterministic regions. Each reachable feature has a reference and a test case.

## Phase 1 — Prove the rendering approach

Create a separate apps/desktop-rust prototype. Render one representative dashboard slice with the holographic core, particles, translucent panels, exact typography, a scrolling list and editable text. Exercise the mini overlay while resizing and moving between monitors.

Compare native widget candidates on the same slice. Test text shaping, caret placement, IME, keyboard focus, screen reader output, transparent windows and GPU composition. Separately prove the terminal grid, map pan/zoom and any browser-dependent speech or media behavior with small samples before committing.

Benchmark DirectX 12 and Vulkan where available using identical release builds, scene, resolution and refresh rate. Record unavailable backends and compare frame pacing, input latency and rendering differences.

**Exit** — Document the selected stack, measured results and remaining gaps. If effects, typography or input miss the targets, isolate the failing layer and repeat the prototype. Keep Electron as the shipping build until the gaps close.

## Phase 2 — Build the native shell

Port title bar, navigation, layout, theme values, fonts, icons, dialogs, focus order and overlay. Match minimize, maximize, restore, fullscreen, always-on-top, drag regions and close behavior. Test DPI changes, sleep/resume and graphics device recovery.

Use elapsed time for motion and redraw only when visible content changes. Keep file access, network requests and decoding off the UI thread. Measure frame time before adding caches or threads.

**Exit** — Shell screenshots and window interaction tests pass across the display matrix. Hidden views stop animating.

## Phase 3 — Complete the HUD

Port the dashboard, holographic core, particle network, arc reactor, sphere and wormhole wherever active. Match camera, geometry, shader colors, blending order, blur, bloom and timing. Carry over the lifecycle scenarios in holographic-core/__tests__/empirical-lifecycle.test.ts. Add image, weather, stock, email and map widgets using the same fixtures.

**Exit** — Compare each effect alone and all active layers together. Run the motion, input and stability checks while switching views and toggling the overlay. No silent reduction in resolution, particle count or effects.

## Phase 4 — Migrate the remaining screens

Deliver one batch per approval. Each batch must match its Phase 0 references, pass the critical checks below and include screenshots, keyboard tests and a performance trace. Stop after each batch. Reconcile the full list with Phase 0 at 4D.

| Batch | Scope | Critical checks |
| --- | --- | --- |
| A | Settings, notes, gallery, app store, task manager, phone | Theme changes, editing, scrolling, images, QR readability and chart updates |
| B | Chat, normal chat, Cowork and Code workspaces | Long histories, Markdown, selection, scroll position and workspace switching |
| C | File explorer, activity feed and terminal | Tree expansion, Unicode cells, paste, resize, rapid output and focus |
| D | Modules, translation, digital documents, speech input and output | Existing controls, permissions, cancellation and unavailable states |

**Exit** — Every reachable state passes the reference checklist. Preserve existing permission boundaries and mocked behavior. Do not enable new shell, microphone or file access as part of visual parity.

## Phase 5 — Protect user data and verify the complete app

Implement a versioned import from a copy of the existing persisted data. Test fresh, populated, malformed and repeated imports. Compare settings, workspace state and other persisted fields after restart. Keep original data untouched and test a return to Electron. Explain how to export changes created in Rust before rollback.

Run the full matrix on minimum and typical hardware. Stress the HUD during scrolling, terminal output and rapid navigation. Profile CPU, GPU, allocations and frame presentation separately. Fix measured bottlenecks and rerun the same workloads.

**Exit** — Attach a per-screen comparison report, performance traces, import results and rollback rehearsal. Any unexplained visual difference or missed target blocks cutover.

## Phase 6A — Package and pilot

Package a side-by-side Windows build. Verify clean install, upgrade, restart, offline startup and uninstall with separate data directories. Pilot the Rust build with the Electron installer and data backup available. Revert on data loss, visual regression, crashes or repeatable frame pacing failures.

**Exit** — Review the installer, pilot issues and recovery steps. Leave the default application unchanged.

## Phase 6B — Make Rust the default

After explicit cutover approval, archive the previous release, switch the default launch and build paths to Rust, and verify startup, data access and recovery on a test installation. Keep Electron available.

**Exit** — Show that the default build launches Rust and that restoring Electron works with the backup. Stop before deleting anything.

## Phase 6C — Optional Electron retirement

Require a separate instruction explicitly authorizing Electron removal. Review the deletion list against shared assets, tests and user data. Remove only superseded files and dependencies. Run a clean build, install and smoke test.

**Exit** — Verify the standalone Rust package and retained recovery archive. Report the final diff and any outstanding issues.

## First milestone

Deliver the reference pack and one measured native dashboard slice. Use its results to estimate the remaining work by screen and rendering risk. The migration plan itself contains no benchmark results.
