# Migration Plan — Remaining Native-Parity Limitations

> **Standalone migration folder.** All migration rules, status, evidence pointers, and remaining-limitations work live here in `.agents/migration-plan/`, completely separate from the main project rules.
>
> **Status:** Planned, awaiting explicit user approval before executing Step 1. Existing repository-root `RUST-UI-MIGRATION.md` remains untouched for historical phase history (Phases 0–6C).

Read [MIGRATION-RULES.md](MIGRATION-RULES.md) and [STATUS-AND-EVIDENCE.md](STATUS-AND-EVIDENCE.md) before executing any step below.

---

## Target & Constraints

- **Current build:** `apps/desktop-rust/target/Jarvis-Windows.zip` (SHA-256 `8D741AD435B12A6A8EEEE7C6D24836CC8E3E7606F37EA41F25D285C33AFDB0A6`, binary `0C0F37DEEC7CA3C26E422D9C4938877D00CEC422B7CA70B36A633DE630E12FC7`).
- **Scope:** Close or honestly document the remaining limitations inside the **current** native-parity phase. **Do not start a new migration phase.**
- **Thresholds (fixed, never weakened):**
  - Wide/maximized Vulkan pixel cadence (`1920×1032`, 75 Hz): `≥ 99%` of presented frame intervals `≤ 14.67 ms`, max gap `≤ 50 ms`, unmodified `docs/phase-6a/perf/pixel-audit.py`.
  - Input latency: p95 `< 50 ms` across typing, scrolling, dragging, and view switching (`30` matched events each).
  - Endurance: `≥ 1,800 s` synthetic run with no crashes, stale frames, or sustained memory/handle/GPU-shared growth (`docs/phase-6a/perf/release.py`).
  - Visual parity: 522 PNGs (6 sets × 87) separate from GPU cadence checks.

---

## Execution Steps

### Step 1 — Wide/Maximized 99% Vulkan Cadence (`1920×1032`, Open Gate)
- **Why open:** Quarter-res backplate pass (`scene.rs`/`scene.wgsl`) cut app GPU 3D by ~30% (`63.47%/58.39% → 43.48%/41.29%`), yet `pixels126-1..3` still missed `99%` (`87.089% / 97.844% / 97.333%`) during active background GPU load (`Discord` ~10%, `Antigravity` ~5–23%) plus an external 1.000 s wall-clock presentation dipole seen even in standalone `DwmFlush()` and minimal Vulkan/DX12 solid-color controls.
- **Actions:**
  1. Run 3× 60 s Vulkan trials on a **quiet desktop** using fresh `-Trial` names:
     ```powershell
     python ./pilot/active-display.py pwsh -NoProfile -File ./pilot/display.ps1 -Binary target/release/jarvis-probe.exe -PresentMode vsync -Backend vulkan -Case cadence -Wide -VerifyPixels -Seconds 60 -Trial pixels127-1
     ```
     (repeat for `pixels127-2`, `pixels127-3`). Log `\GPU Engine(*engtype_3D)\Utilization Percentage` per process; never close user apps automatically.
  2. Audit with unmodified `python ../../docs/phase-6a/perf/pixel-audit.py <trials...>`.
  3. If non-dipole misses remain, profile `ui-only` (~23.41%) and `network.rs` pair rendering/culling. Back up `src/` files before any ablation; keep any change minimal and re-run Step 7 gates.
  4. If only the external 1.000 s wall-clock dipole remains, record it honestly as a Windows/DWM/Intel-driver hardware finding — do not add timer hacks or alter thresholds.
- **Exit:** Either 3/3 quiet-desktop trials pass `≥ 99%` with max `≤ 50 ms`, or raw evidence conclusively documents the external limit with all failed runs preserved.

### Step 2 — Fresh 30-Minute Endurance & Memory Stability Test
- **Why open:** Last endurance run (`docs/phase-6a/perf/release111.txt`, 22 Dec 2026, rev 31 `A9012893...`) predates Phase 6B, Phase 6C, local Ollama/speech/translation, and the quarter-res backplate pass.
- **Actions:**
  1. Run a fresh `≥ 1,800 s` synthetic endurance trial against the current (or Step 1-updated) `Jarvis-Windows.zip` executable with a fresh trial name, producing `stability.csv` and `events.txt`.
  2. Validate via `docs/phase-6a/perf/release.py` (check cycles, resizes, overlays, rapid bursts, private bytes, shared GPU memory, and handles — first/last + 5-min medians).
- **Exit:** Fresh endurance log saved under `docs/phase-6a/perf/` and referenced accurately in `docs/native-parity/README.md`.

### Step 3 — Translation UI Assertion & Local Ollama UX Hardening
- **Why open:** `apps/desktop-rust/model-check.ps1` currently checks only `Output [1-9][0-9]* chars` (passing on `2 chars` in `model-ui126.txt` vs `4 chars` in `model-ui5.txt`), while `local_model::tests::installed_model` explicitly asserts `"hola"` for `"hi"`. Cold starts take 96–140 s and require externally installed Ollama + `qwen3:4b`.
- **Actions:**
  1. Diagnose why the synthetic UI run produced `2 chars` instead of `"hola"` (check prompt submission, translation mode, or model output truncation/parsing).
  2. Strengthen `model-check.ps1` to verify meaningful expected output content (synthetic prompt only, no model pulls, no cloud APIs).
  3. Confirm clear UI status/error messages for missing `ollama.exe`, missing `qwen3:4b`, and > 90–120 s cold starts.
  4. If Rust code changes, add regression unit tests first and re-run Step 7 gates.
- **Exit:** `model-check.ps1` passes against the packaged ZIP with real content validation and clear cold-start/missing-dependency errors.

### Step 4 — Physical Audio & Missing-Pack Edge Cases
- **Why open:** Current `System.Speech` tests use in-memory audio streams only (`Microsoft David Desktop (en-US)`, `Microsoft Zira Desktop (en-US)`, `en-US` recognizer).
- **Actions:**
  1. Add synthetic tests for missing voice / missing language-pack error handling (no hardware mutation).
  2. Provide a short manual checklist for the user to verify physical microphone capture, speaker TTS playback, voice selection, and minimize/leave-page stop behavior.
- **Exit:** Synthetic fallback tests pass; physical hardware status is reported as user-verified or explicitly unverified (never assumed).

### Step 5 — Visual Comparison Gallery Refresh (`pilot126` or latest)
- **Why open:** `docs/phase-6a/perf/review121.html` reflects `pilot121`, not `pilot126` (or a newer capture if Step 1/3 changes rendering).
- **Actions:**
  1. Keep `review121.*` untouched. Create a fresh review script modeled on `docs/phase-6a/perf/review121.py` comparing the latest 522-capture set against Electron across all 101 matched pairs (29 reference + 72 size/theme).
  2. Record remaining differences honestly (text rasterization, icons, animation phase, particles, offline labels, native controls, transparent vs `#050505` overlay corners).
- **Exit:** Fresh HTML/Markdown comparison gallery generated and linked from `docs/native-parity/README.md`.

### Step 6 — Multi-Monitor / Mixed-DPI Check *(Hardware-Dependent)*
- **Why open:** All display tests ran on one `1920×1080 @ 75 Hz` monitor with simulated scaling (125/150/200%).
- **Actions:** If a second physical monitor is attached, run a manual drag/maximize/DPI-transition smoke test and record results; otherwise keep the single-monitor limitation stated explicitly.
- **Exit:** Hardware coverage or explicit single-monitor limitation documented honestly.

### Step 7 — Scope Sign-Off, Final Release Gate & Stop
- Confirm out-of-scope previews remain explicitly out of scope (cloud credentials, phone pairing, vision, arbitrary terminal commands, task termination, OS startup registration).
- If any code/assets changed during Steps 1–6:
  1. Run `cargo fmt --check` and `cargo clippy --release --locked --all-targets -- -D warnings`.
  2. Run `cargo build --release --locked --bin jarvis-probe` and `cargo test --locked --release -- --include-ignored` with `JARVIS_TEST_MODEL=1` and `JARVIS_TEST_SPEECH=1`.
  3. Run `matrix.ps1` (522 captures), `display.ps1` input latency checks, and runtime checks (`check.ps1`, `module-check`, `utility-check`, `workspace-check`, `keyboard-check`, `accessibility.ps1` under `pwsh`, `model-check.ps1`, `recovery-check.ps1`) with fresh `-Trial` names.
  4. Rebuild `apps/desktop-rust/target/Jarvis-Windows.zip`, verify contents and `Jarvis.exe == Jarvis.sha256 == jarvis-probe.exe`, verify `electron.zip`/`source.zip` hashes are unchanged, and update `docs/native-parity/SHA256SUMS.txt`.
- Update `docs/native-parity/README.md` and `.agents/migration-plan/STATUS-AND-EVIDENCE.md` honestly.
- **Stop and report.** Do not start any new migration phase without explicit user approval.

---

## Rollback Plan

- Preserve `.data/phase-6b/electron-original/electron.zip` and `.data/phase-6c/source.zip` untouched; `docs/native-parity/recovery5.txt` documents Electron rollback rehearsal, and `recovery126.txt` documents native import/restart/export/conflict/bounds rehearsal.
- Before modifying `apps/desktop-rust/src/` files (untracked in git), snapshot copies so any failed experiment restores cleanly with an updated `LastWriteTime`.
- Uninstall previous native packages via `./setup.ps1 Uninstall` before installing a different executable; uninstall preserves the native data directory.
