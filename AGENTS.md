# J.A.R.V.I.S. Project Rules

Main workspace rules for every session in this repository. Rules and skill-selection guide live in `.agents/rules.md` and `.agents/skills-usage.md` (reusable global skills live in `~/.gemini/config/plugins/`).

## Architecture & Scope

- **Active desktop app:** Native Rust (`apps/desktop-rust`, crate `jarvis-probe`) using Iced 0.14 + `wgpu` (WGSL) + Vulkan (`ICED_PRESENT_MODE=vsync`) on Windows.
- **Retired Electron app:** Electron, React, Vite, and TypeScript sources are retired. Verified recovery archives live in `.data/phase-6b/electron-original/electron.zip` and `.data/phase-6c/source.zip` (checksums in `docs/native-parity/SHA256SUMS.txt`). Never delete, modify, or overwrite these archives or live user profiles.
- **Profiles & data:** Native app uses `%LOCALAPPDATA%\JarvisNative\data\profile.json`. Automated tests must use synthetic isolated profiles and never read or mutate live Electron or native user profiles.
- **Local integrations:** Chat and translation call a separately installed Windows Ollama (`qwen3:4b`) over loopback with `OLLAMA_NO_CLOUD=1` and structured JSON output; speech uses installed Windows desktop `System.Speech`. Do not pull models, add telemetry, enable cloud APIs, or grant the model PC/shell control unless explicitly authorized.

## Core Engineering & Safety Rules

- Think before coding; keep changes minimal and surgical; leave unrelated code untouched.
- Preserve unrelated working-tree changes and all existing logs/evidence under `docs/native-parity/`, `docs/phase-5/`, and `docs/phase-6a/`.
- Never weaken thresholds, skip checks, or alter test criteria to make a failing check pass. Report failures honestly.
- After code changes, run `cargo fmt --check`, `cargo clippy --release --locked --all-targets -- -D warnings`, `cargo test --locked --release -- --include-ignored` (with `JARVIS_TEST_MODEL=1` and `JARVIS_TEST_SPEECH=1` for local integrations), rebuild/verify `apps/desktop-rust/target/Jarvis-Windows.zip` and `docs/native-parity/SHA256SUMS.txt`, and update `docs/native-parity/README.md` honestly.
- Back up files in `apps/desktop-rust/src/` before experiments (they are untracked in git), and touch `LastWriteTime` when restoring so Cargo recompiles.
- Keep visual checks (`apps/desktop-rust/matrix.ps1`) separate from GPU performance checks (`apps/desktop-rust/pilot/display.ps1` + `docs/phase-6a/perf/pixel-audit.py`). Do not replace `StagingBelt` with `Queue::write_buffer` on DX12, run `accessibility.ps1` under `pwsh`, and never move the user's physical cursor or close running desktop apps.
- Never run untrusted upstream installers/hooks/telemetry/daemons, edit `~/.gemini/config/config.json`, call restricted mutation RPCs, duplicate global skills into `.agents/`, or commit/push without explicit request.
- Behavioral rules and skill-selection guide live in `.agents/rules.md` and `.agents/skills-usage.md`.
