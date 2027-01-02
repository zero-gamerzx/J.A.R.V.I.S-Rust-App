# Migration Status & Evidence Tracker

Standalone snapshot for `.agents/migration-plan/`. Detailed historical phase logs remain in `RUST-UI-MIGRATION.md`, `docs/native-parity/README.md`, `docs/phase-5/`, and `docs/phase-6a/` (all preserved untouched).

## Completed Historical Phases (Summary)

- **Phases 0–4D:** Reference pack, Iced + `wgpu`/WGSL renderer choice, native shell, animated HUD, utility/chat/explorer/module screens approved.
- **Phase 5:** Data recovery rehearsal and full 522-image matrix established.
- **Phase 6A–6C:** Side-by-side pilot, native Rust switch, and Electron retirement completed with verified recovery archives.

## Current Package & Archive Checksums

| Artifact | SHA-256 | Status |
|---|---|---|
| `apps/desktop-rust/target/Jarvis-Windows.zip` | `7DD347AC70F5A0AD9C7FADAEACB8A80E821E181B3839F21263DB6EA46D89F5BF` | Current (supersedes `579A1B50...`, `BD4BCEA3...`, `8D741AD4...`, `3506654F...`) |
| `Jarvis.exe` / `Jarvis.sha256` / `jarvis-probe.exe` | `A0A46EEF417C5CEB99BD43F66EE055BD0C3E1515F51366F50DD07E36D3EF5B87` | Match verified |
| `.data/phase-6b/electron-original/electron.zip` | `63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C` | Verified unchanged |
| `.data/phase-6c/source.zip` | `62451AC134DB185722E1E14DD69752B57AD16E5B0CE1EE497F21CDAE9F0AE977` | Verified unchanged |

## Verified on Current Build (`A0A46EEF...` / `7DD347AC...`)

- `cargo fmt --check`, strict `clippy` (`docs/native-parity/lint132.txt`), debug build (`build132-debug.txt`), release build (`build132.txt`)
- Release tests: **49/49 passed** in 113.87 s (`tests132.txt`, `JARVIS_TEST_MODEL=1`, `JARVIS_TEST_SPEECH=1`, `--include-ignored`; includes `dashboard_mic_opens_speech_to_text_in_shell_mode`, `direct_launch_enables_shell_mode`, `installed_model`, `local_speech_round_trip_without_microphone_or_playback`, `missing_voice_and_language_report_clear_errors`)
- Direct-launch & tab switching (`direct-launch-132.txt`, zero cursor moves): `RELEASE-NO-SHELL` and `DEBUG-NO-SHELL` opened at `1280×800`, `WM_NCHITTEST` `30/30` tab points `HTCLIENT`, `F6` cycled all 10 tabs (plus `900×670`, `400×620`, all sub-tabs `4+3+8+6`, 3 themes, overlay on release)
- Runtime, offline, accessibility & bounds (10/10 passed, zero cursor/keyboard hijacking): `install132`, `module-check-132`, `utility-check-132`, `workspace-check-132`, `keyboard-check-132`, `accessibility-132` (after adding `-Environment @{PROBE_PACED='1'}` and removing unnecessary `SetForegroundWindow` in `accessibility.ps1`), `model-ui132` (`4 chars`), `recovery132`, `offline132` (AppContainer), `bounds132` (8/8 stale `WM_SIZE`)
- 522/522 visual matrix (`pilot132`, `screens132.txt`, `review132.html`, `scaled132.html`, `visual132.md`): 29-screen mean **`4.892 / 255`** (vs `4.926` in `pilot128`), 72-pair mean **`9.323 / 255`** (vs `9.495` in `pilot128`, `11.717` in rev 17; `higher 0`)
- Wide/maximized `1920×1032` Vulkan cadence (`pixels132-wide.txt`): **3/3 PASSED** (`99.844%`, `99.844%`, `99.778%`, max `26.807 ms`)
- `1280×800` Vulkan cadence (`pixels132-1280.txt`): **3/3 PASSED** (`99.711%`, `99.711%`, `99.800%`, max `16.124 ms`)
- Mixed-route transitions (`timing132.txt`, `timing132-pct.txt`): **3/3 PASSED** (`99.550%`, `99.658%`, `99.592%` ≤ 14.67 ms, worst `22.379 ms`)
- 30-min Vulkan endurance (`endurance132d.txt`): **PASSED** (`382` cycles / `1,803.140 s`, `1,528` resizes, `382` restores, `77` overlays, `693` rapid navigations, `77` bursts, `gpu_committed` `94.414 → 94.734 MiB` — `0.000 MiB` drift final 25 min, `handles` `395 → 388`, `0 B` stderr; earlier interrupted `endurance132` `686.378 s`, `endurance132b` `611.059 s`, and `endurance132c` ~25 s preserved honestly)

## Verified on Prior Build `63FBB49A...` (Unchanged `scene.rs`/`scene.wgsl`/Event Paths)

- Prior 30-min Vulkan endurance (`endurance130.txt`): **PASSED** (`375` cycles / `1,801.677 s`, `gpu_committed` `94.406 → 94.738 MiB`, `handles` `395 → 388`, `0 B` stderr; `endurance128` & `endurance129` preserved)
- Input latency (`latency128.txt`, 120/120 matched; skipped in `132` because `display.ps1` uses `Cursor::Position`, `mouse_event`, and `SetForegroundWindow`): p95 typing 38.363 ms, scrolling 37.842 ms, dragging 38.918 ms, switching 39.825 ms (3 single outliers `53.25–53.47 ms`)
- Rust Anything helper bridges: `docs/phase-6a/perf/behavior37/gates.log` (`0` across all 9 bridges)
