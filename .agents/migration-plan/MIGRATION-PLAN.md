# Migration Plan — Remaining Native-Parity Limitations

> **Standalone migration folder.** All migration rules, status, evidence pointers, and remaining-limitations work live here in `.agents/migration-plan/`, completely separate from the main project rules.
>
> **Status:** All executable in-scope software fixes, zero-hijack verification checks, and the clean 30-minute Vulkan `vsync` endurance run completed on build `132` (`2027-01-02`, package `7DD347AC...` / binary `A0A46EEF...`; see [STATUS-AND-EVIDENCE.md](STATUS-AND-EVIDENCE.md) and `docs/native-parity/README.md`). External hardware, dependency, cursor-moving latency script, visual rasterization, and out-of-scope boundaries remain documented honestly. Existing repository-root `RUST-UI-MIGRATION.md` remains untouched for historical phase history (Phases 0–6C).

Read [MIGRATION-RULES.md](MIGRATION-RULES.md) and [STATUS-AND-EVIDENCE.md](STATUS-AND-EVIDENCE.md) before executing any step below.

---

## Target & Thresholds (Fixed, Never Weakened)

- **Wide/maximized Vulkan pixel cadence (`1920×1032`, 75 Hz):** `≥ 99%` of presented frame intervals `≤ 14.67 ms`, max gap `≤ 50 ms`, unmodified `docs/phase-6a/perf/pixel-audit.py`.
- **`1280×800` Vulkan pixel cadence (75 Hz):** `≥ 99%` `≤ 14.67 ms`, max gap `≤ 50 ms`.
- **Input latency:** p95 `< 50 ms` across typing, scrolling, dragging, and view switching (`30` matched events each).
- **Endurance:** `≥ 1,800 s` synthetic run with no crashes, stale frames, or sustained memory/handle/GPU-committed growth (`docs/phase-6a/perf/release.py`).
- **Visual parity:** 522 PNGs (6 sets × 87) separate from GPU cadence checks.

## Completed Checklist

- **Step 1 — Wide/maximized `1920×1032` & `1280×800` Vulkan cadence:** Passed **3/3 each** on build `132` (`pixels132-wide.txt`: `99.844%`, `99.844%`, `99.778%`; `pixels132-1280.txt`: `99.711%`, `99.711%`, `99.800%`; mixed routes `timing132-pct.txt`: `99.550%`, `99.658%`, `99.592%`); prior failed runs preserved.
- **Step 2 — 30-minute endurance & memory stability:** **PASSED on build `132` (`endurance132d.txt`)** — `382` cycles / `1,803.140 s`, `1,528` resizes, `382` restores, `77` overlays, `693` rapid navigations, `77` bursts, `gpu_committed` `94.414 → 94.734 MiB` (`0.000 MiB` drift final 25 min), `handles` `395 → 388`, `0 B` stderr. Earlier interrupted `132`/`132b`/`132c` and prior `endurance130` (`1,801.677 s`) preserved honestly.
- **Step 3 — Translation & local Ollama UX hardening:** `local_model.rs` maps exit codes `3`–`6` to specific error messages; `installed_model` asserts `"hola"`, `"buenos días"`, and `"4"`; `model-ui128`, `model-ui131b`, and `model-ui132` passed (`4 chars`).
- **Step 4 — Audio fallback tests:** Synthetic `missing_voice_and_language_report_clear_errors` passed (`tests132.txt`, 49/49); physical mic/speaker check remains manual.
- **Step 5 — Visual comparison gallery refresh:** Generated `docs/phase-6a/perf/review132.html`, `scaled132.html`, `visual132.md`, and `scaled132.md` (`pilot132`, 522 PNGs): 29-screen mean improved **`4.926 → 4.892 / 255`**, 72-pair mean improved **`9.495 → 9.323 / 255`**, `higher 0`.
- **Step 6 — Offline, bounds, direct-launch tab fix, accessibility script fix & final UX polish (`132`):** Fixed `resolve_shell_mode` direct launch (`1280×800`), fixed `accessibility.ps1` (`-Environment @{PROBE_PACED='1'}` and removed unnecessary `SetForegroundWindow`), routed dashboard Mic button to `MODULES → Speech-to-Text` in shell mode (`Msg::OpenSpeech`), replaced OS scrollbars and hidden narrow `shell-tabs` scrollbar with thin translucent emerald pill scrollbars (`ui::scrollbar_style`), and styled `Reset Defaults` on `SETTINGS → Appearance`. All zero-hijack runtime checks passed (`RELEASE-NO-SHELL`, `DEBUG-NO-SHELL`, `install132`, `module-check-132`, `utility-check-132`, `workspace-check-132`, `keyboard-check-132`, `accessibility-132`, `model-ui132`, `recovery132`, `offline132`, `bounds132`).
- **Step 7 — Package, checksums & docs:** Rebuilt `Jarvis-Windows.zip` (`7DD347AC...`), verified `electron.zip`/`source.zip` unchanged, updated `docs/native-parity/SHA256SUMS.txt` and `docs/native-parity/README.md`.

## Remaining Open Boundaries (Honest List)

1. Multi-monitor, mixed-DPI, `60 Hz`, and `120 Hz` hardware tests (only one `1920×1080` ~74/75 Hz monitor available).
2. Physical microphone, speaker, and camera verification (only in-memory `System.Speech` tested).
3. External Windows Ollama + `qwen3:4b` dependency (not bundled inside `Jarvis-Windows.zip`; cold starts can exceed 2 min).
4. Busy-desktop cadence sensitivity (Windows 1.000 s wall-clock dipole + heavy background GPU apps).
5. Cursor-moving latency script (`display.ps1 -Case type|scroll|drag` uses `Cursor::Position`, `mouse_event`, and `SetForegroundWindow`, so `latency128.txt` remains cited to avoid hijacking mouse/keyboard).
6. Remaining visual parity differences vs Electron (`4.892/255` mean diff on 29 screens — fonts, icons, particles, `settings-appearance` layout, transparent overlay corners).
7. Intentionally disabled / preview-only features (cloud API keys, phone ADB pairing, vision, arbitrary shell execution, real task termination, OS startup registration).
