# Migration Status & Evidence Tracker

Standalone snapshot for `.agents/migration-plan/`. Detailed historical phase logs remain in `RUST-UI-MIGRATION.md`, `docs/native-parity/README.md`, `docs/phase-5/`, and `docs/phase-6a/` (all preserved untouched).

## Completed Historical Phases (Summary)

- **Phases 0–4D:** Reference pack, Iced + `wgpu`/WGSL renderer choice, native shell, animated HUD, utility/chat/explorer/module screens approved.
- **Phase 5:** Data recovery rehearsal and full 522-image matrix established.
- **Phase 6A–6C:** Side-by-side pilot, native Rust switch, and Electron retirement completed with verified recovery archives.

## Current Package & Archive Checksums

| Artifact | SHA-256 | Status |
|---|---|---|
| `apps/desktop-rust/target/Jarvis-Windows.zip` | `8D741AD435B12A6A8EEEE7C6D24836CC8E3E7606F37EA41F25D285C33AFDB0A6` | Current (supersedes `3506654F...`) |
| `Jarvis.exe` / `Jarvis.sha256` / `jarvis-probe.exe` | `0C0F37DEEC7CA3C26E422D9C4938877D00CEC422B7CA70B36A633DE630E12FC7` | Match verified |
| `.data/phase-6b/electron-original/electron.zip` | `63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C` | Verified unchanged |
| `.data/phase-6c/source.zip` | `62451AC134DB185722E1E14DD69752B57AD16E5B0CE1EE497F21CDAE9F0AE977` | Verified unchanged |

## Verified on Current Build (`0C0F37DE...`)

- `cargo fmt --check`, strict `clippy` (`docs/native-parity/lint126.txt`), release build (`build126.txt`)
- Release tests: **46/46 passed** (`tests126.txt`, `JARVIS_TEST_MODEL=1`, `JARVIS_TEST_SPEECH=1`, `--include-ignored`, 140.66 s)
- Quarter-res backplate pass (`scene.rs`/`scene.wgsl`): ~30% app GPU 3D reduction (`orig-w1/w2`: 63.47%/58.39% → `opt-w1/w2`: 43.48%/41.29%)
- 522/522 visual captures (`docs/phase-5/pilot126/`, `screens126.txt`, `comparison126.txt`) — all 18 overlays bit-identical (`max_px=0`), `wide`/`150`/`200` mean `0.0274–0.0303/255`, `minimum` `0.0594/255`
- Input latency (`latency126.txt`, 120/120 matched Vulkan `vsync`): p95 typing 36.393 ms, scrolling 38.522 ms, dragging 37.094 ms, switching 36.731 ms (drag/switch each had 1 outlier > 50 ms)
- Runtime checks: `package126`, `install126`, `module-check-126`, `utility-check-126`, `workspace-check-126`, `keyboard-check-126`, `accessibility-126`, `model-ui126`, `recovery126` (`recovery5.txt` preserved for Electron rollback)
- Rust Anything deterministic helper replay: `docs/phase-6a/perf/behavior37/` (3,699 cases across 9 helper bridges)

## Open Remaining Limitations

| # | Item | Current Evidence / Gap | Planned Step |
|---|---|---|---|
| 1 | Wide/maximized 99% Vulkan cadence (`1920×1032`) | `pixels123` 98.555%, `pixels124-1..3` 98.867%/99.289%/98.578%, `pixels126-1..3` 87.089%/97.844%/97.333% (active bg GPU + 1.000 s wall-clock dipole) | Step 1 |
| 2 | 30-min endurance / memory stability age | `release111.txt` is from 22 Dec 2026 on rev 31 (`A9012893...`), predating Phase 6B/6C, Ollama/speech/translation, and backplate pass | Step 2 |
| 3 | Translation UI assertion & Ollama UX | `model-check.ps1` checks length only (`2 chars` in `model-ui126.txt` vs `4 chars` in `model-ui5.txt`); external Ollama + `qwen3:4b`, 96–140 s cold start | Step 3 |
| 4 | Physical speaker/mic & missing packs | Only in-memory `System.Speech` streams tested (`David`/`Zira` `en-US`, `en-US` recognizer) | Step 4 |
| 5 | Visual comparison gallery age | `review121.html` compares `pilot121`, not `pilot126` | Step 5 |
| 6 | Multi-monitor / mixed-DPI hardware | Single `1920×1080 @ 75 Hz` monitor with simulated scaling only | Step 6 |
| 7 | Out-of-scope placeholders | Cloud credentials, phone pairing, vision, terminal commands, task termination, OS startup registration | Step 7 |
