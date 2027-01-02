# Migration Rules (Standalone — Separate From Main Project Rules)

These rules apply **only** inside the J.A.R.V.I.S. Electron-to-native-Rust migration and remaining-limitations work tracked in this folder (`.agents/migration-plan/`). They are intentionally separated from the main project rules.

## Phase & Approval Gates

1. Work only within the explicitly approved phase or remaining-limitations scope.
2. Never start a new migration phase without explicit user approval.
3. Finish the active scope, run its checks, report results honestly, and stop for review.
4. Passing tests, silence, or plan creation alone never authorize later phases.

## Archive, Data & Rollback Protection

1. Never delete, modify, or overwrite `.data/phase-6b/electron-original/electron.zip` or `.data/phase-6c/source.zip`.
2. Never read or mutate live Electron profiles or live `%LOCALAPPDATA%\JarvisNative\data\profile.json` during automated checks; use synthetic isolated profiles only.
3. Re-verify archive SHA-256 checksums against `docs/native-parity/SHA256SUMS.txt` whenever updating the release package.
4. Preserve previous rollback evidence (`docs/native-parity/recovery5.txt`, `recovery126.txt`, `recovery128.txt`, `recovery131b.txt`).

## Parity, Performance & Evidence Discipline

1. Separate **visual parity checks** (522 captures via `apps/desktop-rust/matrix.ps1`) from **GPU performance checks** (`apps/desktop-rust/pilot/display.ps1` + unmodified `docs/phase-6a/perf/pixel-audit.py`).
2. Keep authoritative visual parity references intact; never substitute generic UI redesigns.
3. Use Rust Anything (`docs/phase-6a/perf/behavior37/`, 3,699 cases across nine helper bridges) record/replay/diff evidence only for unchanged deterministic migrated helpers. Verify new Windows, model, speech, and shader/presentation behavior independently.
4. Preserve every failed trial and log honestly. **Never weaken thresholds, skip checks, or modify audit scripts** to turn a failing run into a pass.
5. Never move the user's physical cursor or close running apps during tests; record background GPU engine utilization instead.
6. Never claim full parity, full offline functionality, or passing cadence/endurance validation without fresh matching evidence for the current build.
7. Never pull Ollama models, enable cloud APIs, add telemetry, or grant Ollama PC/shell control unless explicitly authorized.

## Release Gate (When Code Changes)

Before closing a migration step that edits code:
- `cargo fmt --check`
- `cargo clippy --release --locked --all-targets -- -D warnings`
- `cargo build --release --locked --bin jarvis-probe`
- `cargo test --locked --release -- --include-ignored` (with `JARVIS_TEST_MODEL=1` and `JARVIS_TEST_SPEECH=1` for local integrations)
- Rebuild `apps/desktop-rust/target/Jarvis-Windows.zip`, verify extracted contents (`Jarvis.exe == Jarvis.sha256 == jarvis-probe.exe`), update `docs/native-parity/SHA256SUMS.txt`, and update `docs/native-parity/README.md` honestly.
