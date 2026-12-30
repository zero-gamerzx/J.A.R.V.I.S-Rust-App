# J.A.R.V.I.S. Native Rust Project Rules

Main repository rules (independent of any migration plan). Follow these on every coding, testing, packaging, and documentation task.

## Application Boundaries

- **Active target:** `apps/desktop-rust` (crate `jarvis-probe`, Iced 0.14 + `wgpu`/WGSL + Vulkan `ICED_PRESENT_MODE=vsync` on Windows).
- **No Electron revival:** Do not restore or recreate retired Electron, React, Vite, or TypeScript source trees in the workspace.
- **Protected archives & profiles:** Never modify, overwrite, or delete `.data/phase-6b/electron-original/electron.zip`, `.data/phase-6c/source.zip`, `%LOCALAPPDATA%\JarvisNative\data\profile.json`, or any live Electron user profile. All automated tests must use isolated synthetic profiles.
- **Local-only AI & speech:** Ollama (`qwen3:4b`) runs via loopback with `OLLAMA_NO_CLOUD=1` and structured JSON output; speech uses installed Windows desktop `System.Speech`. Do not pull models, add telemetry, enable cloud APIs, or grant PC/shell control without explicit authorization.

## Editing & Code Quality

- Make minimal, surgical changes that match the surrounding Rust/WGSL/PowerShell style.
- Do not introduce new dependencies or speculative abstractions without concrete need.
- Back up any edited file under `apps/desktop-rust/src/` before ablation or rollback experiments (untracked in git) and update `LastWriteTime` on restore so Cargo detects the change.
- Do not replace `StagingBelt` with `Queue::write_buffer` on DX12 (Intel DX12 retained 87-byte blocks per write).
- Preserve existing visual parity references; do not apply generic redesigns to J.A.R.V.I.S. screens without explicit request.

## Verification & Honesty

- Keep visual checks (`apps/desktop-rust/matrix.ps1`) separate from GPU performance checks (`apps/desktop-rust/pilot/display.ps1` + `docs/phase-6a/perf/pixel-audit.py`).
- Preserve all failed logs and run directories. Never weaken thresholds, drop failing assertions, or alter audit scripts to force a pass.
- After code changes, verify formatting, strict Clippy, release build, release tests (with `JARVIS_TEST_MODEL=1` and `JARVIS_TEST_SPEECH=1` where applicable), ZIP package contents, SHA-256 checksums, and `docs/native-parity/README.md`.
- Run `apps/desktop-rust/accessibility.ps1` under PowerShell 7 (`pwsh`), not Windows PowerShell 5.1.
- Never close the user's running desktop apps during benchmarking; record background GPU usage instead.

## Safety & Repository Hygiene

- Never run untrusted upstream installers, hooks, telemetry, uploads, or background daemons.
- Never hand-edit `~/.gemini/config/config.json` or call restricted Language Server state-mutation RPCs.
- Keep reusable third-party skills globally in `~/.gemini/config/plugins/` — never duplicate them into `.agents/skills/`.
- Never commit, push, or delete prior evidence unless explicitly asked.
