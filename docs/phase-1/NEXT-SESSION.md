# J.A.R.V.I.S. Rust migration — session prompt

Phase 1 approved and archived. [Phase 2](../phase-2/README.md) approved. [Phase 3](../phase-3/README.md) awaits review.

**16 December update** — Read [the latest report](refine16/REPORT.md) first. Both long runs completed again. The previous 58.79 ms gap did not recur. Private-memory growth, variable input latency, accessibility and visual differences remain open. The instructions below describe earlier work. Await explicit direction before further work.

Continue implementation in E:\Projects\J.A.R.V.I.S\J.A.R.V.I.S-Electron-App. Work on **Phase 1 only**. Phase 0 is approved. Phase 1 remains under review. Preserve Electron, its data, existing work and earlier evidence. Aim for native Rust UI parity and smooth motion without redesign. Keep the provisional Iced/wgpu prototype in apps/desktop-rust, with paced DX12 preferred and Vulkan as comparison.

## Work with a small context

Read .agents/skills/karpathy-rules/SKILL.md, the index .agents/SKILLS.md, and only the approval rules, targets and current phase in RUST-UI-MIGRATION.md. Check git status and relevant diffs. Consult docs/phase-1/README.md and apps/desktop-rust/README.md selectively. Use all relevant skills from the 18-source catalog as needed, loading one task at a time. Use one planner, targeted Serena searches, Context7 for new APIs, TDD, ECC Rust checks, performance and accessibility skills, then code review and handoff. Avoid loading entire repositories, logs or skill collections. Keep raw evidence in files. No global hooks, external uploads or automatic caller switches.

## Execute in order

1. Verify the existing changes first. The last documented aligned errors were 6.11 compact and 5.60 wide. Later ring, glow, typography, capture timing and test script edits remain provisional. The endurance run ended around 506 seconds after minimization and produced no complete wide trace. Treat docs/phase-1/endurance as incomplete. Check for running probes before launching anything. Use a fresh trial name.
2. Use https://github.com/erkamyaman/rust-anything.git at c0f1d52f3e375e5676adbfe7e00ad9a233e22388 as the behavior verification reference. Check .data/rust-anything and the local CLI first. Read docs/examples/first-port.md and verify commands against the pinned version. If needed build a project-local CLI. Run doctor and analyze on the relevant source. Pilot one deterministic TypeScript helper such as calculateRingSpeed in the holographic core using an isolated fixture. Record sanitized idle, other state and blended inputs, replay against equivalent Rust logic and run diff and gate. Verify a deliberate mismatch fails in a disposable copy. Report covered cases, tolerances, skips and failures. Distinguish fixture results from actual renderer coverage. If unsupported, document why and use paired fixture tests. Repeat for applicable units within each approved phase.
3. Build and check the locked release, formatting, tests and Clippy. Compare 900×670 and 1920×1032 against docs/phase-0/reference. Verify dimensions, fixed animation poses and repeatability. Review overlays, difference images, typography, particles, orbits, blur and clipping. Fix regressions and retest.
4. Follow the endurance commands in apps/desktop-rust/README.md. Verify 600 seconds of full-size DX12 with resource and window-state samples. Compare Vulkan, test keyboard input, resize, minimize/restore, DPI and accessibility. Separate redraws, synthetic latency and physical presentation. Report unavailable hardware checks. Apply the migration document's release criteria separately, including three 60-second runs and 30-minute stability testing. Never infer zero lag or pixel parity from averages.
5. Save commands, evidence, remaining gaps and rollback in docs/phase-1. Return a short review with links and stop. Approval alone accepts the current phase. Only an explicit instruction to start the next phase authorizes more work.

## Roadmap for later approvals

2 native shell, overlay, DPI and keyboard → 3 animated HUD → 4A utilities and settings → 4B chat and workspaces → 4C explorer, activity and terminal → 4D modules and remaining screens → 5 recovery and regression → 6A side-by-side pilot → 6B default switch and rollback → 6C optional Electron removal with separate explicit authorization. Stop at every numbered or lettered checkpoint.
