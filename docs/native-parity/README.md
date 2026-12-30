# Native Windows verification

This build supersedes the Phase 6C package and the earlier `3506654F...` native-parity package (see [SHA256SUMS.txt](SHA256SUMS.txt) and [package126.txt](package126.txt)). The archived Electron application, source snapshot, and rollback checks remain separate (`electron.zip` and `source.zip` checksums are verified unchanged). The native app uses its own profile. Automated tests use synthetic profiles and never import the live Electron profile.

## Running locally

Extract `Jarvis-Windows.zip` into a fresh folder. From PowerShell 7.4 or newer in that folder run `./setup.ps1 Install` and then `./setup.ps1 Run` (launches with Vulkan and `ICED_PRESENT_MODE=vsync`). For upgrades close the app first and use the previous package's `./setup.ps1 Uninstall` before installing a different executable. Uninstall keeps the native data directory. Keep a backup of your profile.

## Offline dependencies and local integrations

Chat and translation are **not** self-contained inside `Jarvis-Windows.zip`. They require the separately installed Windows Ollama application (`%LOCALAPPDATA%\Programs\Ollama\ollama.exe`) with `qwen3:4b` already present in the configured model directory. On explicit submission, the app starts its own loopback server (`OLLAMA_NO_CLOUD=1`, `OLLAMA_NUM_PARALLEL=1`, proxy disabled, 360 s timeout) and never pulls a model.

To prevent unclosed thinking blocks from breaking replies, `local_model.rs` requests raw structured JSON (`{"answer": string}`, `additionalProperties: false`, `num_ctx: 4096`, `num_predict: 512`, `temperature: 0.3`, `seed: 42`, `repeat_penalty: 1.1`, `num_thread: 3`, `keep_alive: "2m"`) and rejects empty answers, `<think>`/`</think>` tags, or `done_reason: "length"`. Inputs are capped at 3,000 characters. Chat retains one previous exchange as context only when `previous.chars().count() + draft.chars().count() <= 2900`. Cold starts on this PC took 96 s in [model-ui126.txt](model-ui126.txt) (103 s previously) and 140.66 s across the full test run in [tests126.txt](tests126.txt), and can exceed two minutes. Generated answers and translations can be inaccurate: `local_model::tests::installed_model` explicitly asserted `"hola"` for `"hi"` and passed, whereas the synthetic UI script [model-ui126.txt](model-ui126.txt) only asserts non-empty output length (`Translation ready after 5 s`, `Spanish to English | 2 chars after 0 s` on this run versus `4 chars` in [model-ui5.txt](model-ui5.txt)).

Speech uses installed Windows desktop `System.Speech` components. This machine has `Microsoft David Desktop (en-US)` and `Microsoft Zira Desktop (en-US)` voices and an `en-US` recognizer. Missing voice or language packs restrict playback and recognition. Start listening explicitly to use a microphone. Leaving the page or minimizing ends the speech session. Synthetic speech tests use in-memory audio streams and do **not** verify physical speakers or a microphone.

## Visual comparison

[Gallery](../phase-6a/perf/review121.html) · [29 reference pairs](../phase-6a/perf/visual121.md) · [72 size and theme pairs](../phase-6a/perf/scaled121.html) · [Earlier capture results](comparison3.txt) · [Current 522-image diff vs pilot121](comparison126.txt)

All six sets of 87 native captures (522 images: three themes at wide, fixture, and minimum sizes plus simulated 125%, 150%, and 200% scaling on one monitor) were compared in [comparison3.txt](comparison3.txt) against Electron on a subset of 101 matched pairs (29 reference pairs + 72 theme and size pairs). Mean absolute RGB channel error on the 29 reference pairs fell from 4.999 to 4.926 out of 255 compared with revision 31 (overall 72-pair average fell from 11.717 to 9.491). Text rasterization, icons, animation phases, randomized particles, offline labels, and native controls still differ; the Electron overlay reference is opaque `#050505` while native corners remain transparent.

After the quarter-resolution backplate pass in `scene.rs`/`scene.wgsl`, all 522 captures were regenerated in `docs/phase-5/pilot126` ([screens126.txt](screens126.txt)) and diffed against `docs/phase-5/pilot121` ([comparison126.txt](comparison126.txt)). `wide`, `150`, and `200` averaged `0.0274–0.0303 / 255` (`max_px=2`), `minimum` averaged `0.0594 / 255` (`max_px=3`), and all 18 overlay PNGs matched `pilot121` bit-for-bit (`max_px=0`). `fixture-2-dashboard.png` and `125-1-dashboard.png` had 18 and 8 pixels > 5 on single shifted nav/text rows (`y=69` and `y=449`, matching rows already noted in [comparison3.txt](comparison3.txt)). The Electron gallery (`review121.html`) was not regenerated for `pilot126`, and simulated DPI scaling on a single monitor does not cover multi-monitor mixed-DPI transitions.

## GPU rendering and wide/maximized Vulkan cadence

The 99% frame-interval target (≤ 14.67 ms at 75 Hz, no gap > 50 ms, unmodified [pixel-audit.py](../phase-6a/perf/pixel-audit.py)) **is not passing** on the tested `1920×1032` Vulkan runs (`--shell --wide`, matching the `0 24 1920 1032 0` work-area size recorded in `pixels124-1/JarvisRustPreview/shell.bounds`). Earlier failed/mixed runs are preserved:

- [pixels5.txt](pixels5.txt): `pixels123` 98.555% (longest 27.970 ms)
- [pixels6.txt](pixels6.txt): `pixels124-1` 98.867% (longest 25.371 ms), `pixels124-2` 99.289% (longest 16.356 ms), `pixels124-3` 98.578% (longest 40.206 ms)

Investigation established two separate effects on this PC (Intel Core i3-10105, Intel UHD Graphics 630 driver `31.0.101.2140`, 16 GB DDR4-2400 dual-channel, Windows 11 Build 26100, `1920×1080` at 75 Hz):

1. **Backplate fragment shader cost (fixed in app):** Draw-call ablation showed the smooth radial backplate (`o.kind == 0u` evaluated across all 1,981,440 pixels every frame) accounted for most of the app's GPU 3D load (~39.5%–56% GPU 3D). Moving `backplate_base` into a quarter-resolution (`480×258` at `1920×1032`) offscreen pass in `scene.rs`/`scene.wgsl` — sharing the existing `StagingBelt` command encoder with no extra queue submission, using `BlendState::REPLACE`, keeping full-resolution dithering and pulse ring, and keeping the overlay on the direct path — cut app GPU 3D by **~30%** in interleaved A/B tests (`orig-w1/w2`: 63.47% / 58.39% → `opt-w1/w2`: 43.48% / 41.29%; total system GPU 3D: 83.91% / 78.77% → 66.76% / 65.53%). Optimized `1920×1032` now uses less app GPU 3D than unmodified `1280×800` (43.70%).
2. **System 1.000-second wall-clock dipole (external to shader cost):** Every recorded trial (`pixels100`–`pixels124-3` and `pixels126-1..3`) exhibits a periodic +1.0 to +3.6 ms presentation delay followed by a compensating short frame (`sum ≈ 2 × 13.33 ms`) locked to `wall % 1s ≈ 0.008–0.020 s` (`qpc % 1s ≈ 943 ms` on Dec 22 boot, `920–939 ms` on Dec 25 boot). The same dipole appears in standalone `DwmFlush()` with no app window (`0.63 ms`), a zero-GPU GDI `1920×1032` control (`1.00 ms`, 99.600% pass), and minimal solid-color `1920×1032` swapchain controls with no UI, backplate, core, or network on **both** Vulkan `vsync` (`14.95 ms → 11.35 ms`, 19/25 seconds > 14.67 ms, `clean_p95=13.775 ms`, `max=16.706 ms`) and DX12 `vsync` (`15.18–15.90 ms → 10.77 ms`, 25/25 seconds > 14.67 ms). `DwmGetCompositionTimingInfo` reported `0` dropped and `0` missed DWM frames during a 20 s capture on the optimized build.

Three 60-second `1920×1032` Vulkan reruns after the optimization ([pixels126.txt](pixels126.txt), run Dec 25 while background apps `Discord` ~10% and `Antigravity` ~5–23% GPU 3D were active) still missed the 99% target:

- `pixels126-1`: `59.989s, 3919/4500 (87.089%), longest 80.828 ms` (desktop contention burst during seconds 0–20 with `accumulated=5–6`)
- `pixels126-2`: `59.990s, 4403/4500 (97.844%), longest 40.136 ms` (51 of 89 misses in the 1 s dipole window)
- `pixels126-3`: `59.989s, 4380/4500 (97.333%), longest 40.865 ms` (51 of 100 misses in the 1 s dipole window)

No thresholds or audit criteria were weakened. Wide/maximized 99% Vulkan pixel-cadence validation remains **open** on this machine and requires testing on a quiet desktop (without background GPU consumers) or separate hardware/driver investigation of the 1-second wall-clock presentation dipole.

## Checks run for this build

- Quality gates: `cargo fmt --check`, strict `cargo clippy --release --locked --all-targets -- -D warnings` ([lint126.txt](lint126.txt)), release build ([build126.txt](build126.txt)).
- Release tests ([tests126.txt](tests126.txt)): **46/46 passed** with `JARVIS_TEST_MODEL=1`, `JARVIS_TEST_SPEECH=1`, and `--include-ignored` (including `history_workload`, `local_speech_round_trip_without_microphone_or_playback`, and `installed_model` in 140.66 s).
- Input latency ([latency126.txt](latency126.txt), 120/120 synthetic events matched on Vulkan `vsync`): p95 typing 36.393 ms (worst 37.858 ms), scrolling 38.522 ms (worst 46.394 ms), dragging 37.094 ms (worst 61.358 ms), switching 36.731 ms (worst 59.364 ms). All four met p95 < 50 ms; drag and switch each had one > 50 ms outlier. Desktop-duplication timestamps measure Windows composition, excluding physical input hardware and panel scanout.
- Packaging and runtime checks: [package126.txt](package126.txt), [package126-contents.txt](package126-contents.txt), [install126.txt](install126.txt), [module-check-126.txt](module-check-126.txt), [utility-check-126.txt](utility-check-126.txt), [workspace-check-126.txt](workspace-check-126.txt), [keyboard-check-126.txt](keyboard-check-126.txt), [accessibility-126.txt](accessibility-126.txt), [model-ui126.txt](model-ui126.txt), and [recovery126.txt](recovery126.txt) (native import/restart/export/conflict/bounds rehearsal; the earlier isolated Electron archive launch/rollback rehearsal remains preserved in [recovery5.txt](recovery5.txt), and `electron.zip`/`source.zip` checksums are verified unchanged).

## Scope and remaining limitations

The archived Electron translator and speech playback handlers were empty. Native speech and translation require independent functional checks and local OS/Ollama software. Other original previews include microphone and vision toggles, API configuration, and task termination. Cloud credentials, phone pairing, vision, arbitrary terminal commands, task termination, and operating system startup registration are outside the verified functionality. Offline previews cannot demonstrate those operations. The model cannot operate the PC.

The existing Rust Anything record, replay, and diff evidence (`docs/phase-6a/perf/behavior37/`, 3,699 cases across nine helper bridges) covers only unchanged deterministic migrated functions. New Windows and model integrations, plus shader/presentation changes, have no corresponding working Electron handlers to replay and are verified separately.

Display tests use **one monitor** at 75 Hz. **Endurance-test age:** the last 30-minute stability/memory endurance test ([release111.txt](../phase-6a/perf/release111.txt), 1,803.492 s, 342 cycles, 1,368 resizes) ran on **22 December 2026** against revision 31 (`A9012893...`). It **predates** Phase 6B, Phase 6C, the local Ollama/speech/translation integrations, and the quarter-resolution backplate pass. No 30-minute endurance run has been completed for the current `Jarvis-Windows.zip`. Full parity, full offline functionality, and passing wide/maximized Vulkan cadence validation are **not** claimed.
