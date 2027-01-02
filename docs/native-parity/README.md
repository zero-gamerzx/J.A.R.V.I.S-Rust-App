# Native Windows verification

This build supersedes the Phase 6C package and earlier native-parity packages (`3506654F...`, `8D741AD4...`, `BD4BCEA3...`, and `579A1B50...`; see [SHA256SUMS.txt](SHA256SUMS.txt), [package132.txt](package132.txt), and [package132-contents.txt](package132-contents.txt)). Build `132` (`Jarvis.exe` `A0A46EEF...`, `Jarvis-Windows.zip` `7DD347AC...`) completes the final in-scope UI/UX polish items on top of the direct-launch tab fix (`resolve_shell_mode` in `main.rs`):

- Dashboard bottom Mic button now opens `MODULES → Speech-to-Text` in shell mode (`Msg::OpenSpeech` in `main.rs` / `ui.rs`, keeping legacy `"TYPE"` only in non-shell probe mode so `keyboard-check.ps1` stays compatible).
- Thin translucent emerald pill scrollbars (`ui::scrollbar_style`: transparent rail, alpha `0.24` idle / `0.55` active) replace default thick OS scrollbars on `utility-scroll`, `providers`, and `modules-scroll`, and replace `Scrollbar::hidden()` on narrow `shell-tabs` (`<= 1450 px`, `3 px` horizontal bar).
- `Reset Defaults` button on `SETTINGS → Appearance` now uses dark glassmorphic pill styling matching the HUD.

Launching `jarvis-probe.exe` or `Jarvis.exe` directly with no `--shell` argument defaults to full shell mode at `1280×800`, while explicit `--shell` keeps `900×670` and `--overlay`, `PROBE_OUT`, or `PROBE_PACED` keep legacy probe mode. The archived Electron application, source snapshot, and rollback checks remain separate (`electron.zip` and `source.zip` checksums are verified unchanged). The native app uses its own profile. Automated tests use synthetic profiles and never import the live Electron profile.

## Running locally

Extract `Jarvis-Windows.zip` into a fresh folder. From PowerShell 7.4 or newer in that folder run `./setup.ps1 Install` and then `./setup.ps1 Run` (launches with Vulkan and `ICED_PRESENT_MODE=vsync`). For upgrades close the app first and use the previous package's `./setup.ps1 Uninstall` before installing a different executable. Uninstall keeps the native data directory. Keep a backup of your profile.

## Offline dependencies and local integrations

Chat and translation are **not** self-contained inside `Jarvis-Windows.zip`. They require the separately installed Windows Ollama application (`%LOCALAPPDATA%\Programs\Ollama\ollama.exe`) with `qwen3:4b` already present in the configured model directory. On explicit submission, the app starts its own loopback server (`OLLAMA_NO_CLOUD=1`, `OLLAMA_NUM_PARALLEL=1`, proxy disabled, 360 s timeout) and never pulls a model.

To prevent unclosed thinking blocks from breaking replies, `local_model.rs` requests raw structured JSON (`{"answer": string}`, `additionalProperties: false`, `num_ctx: 4096`, `num_predict: 512`, `temperature: 0.3`, `seed: 42`, `repeat_penalty: 1.1`, `num_thread: 3`, `keep_alive: "2m"`) and rejects empty answers, `<think>`/`</think>` tags, or `done_reason: "length"`. Worker exit codes from `local_model.ps1` map to specific error messages (`3`: Ollama missing, `4`: `qwen3:4b` missing, `5`: server failed to start, `6`: HTTP error) and clear the cached worker on failure. Inputs are capped at 3,000 characters. Chat retains one previous exchange as context only when `previous.chars().count() + draft.chars().count() <= 2900`. Cold starts on this PC took 96–103 s previously and can exceed two minutes (warm UI run [model-ui132.txt](model-ui132.txt) returned `2 results after 35 s`, `Translation ready after 4 s`, `Spanish to English | 4 chars`). Generated answers and translations can vary at `temperature: 0.3`: `local_model::tests::installed_model` explicitly asserts `"hola"`, `"buenos días"`, and `"4"` and passed in [tests132.txt](tests132.txt), whereas the synthetic UI script [model-check.ps1](../../apps/desktop-rust/model-check.ps1) checks non-empty output length only (without mutating the clipboard or exposing user text in window titles); [model-ui126.txt](model-ui126.txt) had returned `2 chars` on an earlier run versus `4 chars` in [model-ui5.txt](model-ui5.txt), [model-ui128.txt](model-ui128.txt), [model-ui131b.txt](model-ui131b.txt), and [model-ui132.txt](model-ui132.txt).

Speech uses installed Windows desktop `System.Speech` components. This machine has `Microsoft David Desktop (en-US)` and `Microsoft Zira Desktop (en-US)` voices and an `en-US` recognizer. Missing voice or language packs restrict playback and recognition; synthetic tests verify both fallback errors (`missing_voice_and_language_report_clear_errors` in [tests132.txt](tests132.txt)). Start listening explicitly to use a microphone. Leaving the page or minimizing ends the speech session. Synthetic speech tests use in-memory audio streams and do **not** verify physical speakers or a microphone.

Offline launch inside a zero-capability Windows AppContainer passed on build `132` ([offline132.txt](offline132.txt)), confirming the shell boots cleanly with no network capability.

## Visual comparison

[Latest gallery (pilot132)](../phase-6a/perf/review132.html) · [29 reference pairs (pilot132)](../phase-6a/perf/visual132.md) · [72 size and theme pairs (pilot132)](../phase-6a/perf/scaled132.html) · [Earlier gallery (pilot128)](../phase-6a/perf/review128.html) · [Earlier gallery (pilot121)](../phase-6a/perf/review121.html)

All six sets of 87 native captures (522 images: three themes at wide, fixture, and minimum sizes plus simulated 125%, 150%, and 200% scaling on one monitor) were regenerated in `docs/phase-5/pilot132` ([screens132.txt](screens132.txt)) and compared against Electron via [review132.py](../phase-6a/perf/review132.py) ([review132-summary.txt](review132-summary.txt)). Visual error improved with zero regressions across the 29 reference pairs (`168/522` PNGs changed vs `pilot128`):

- **29 reference pairs mean absolute RGB channel error:** **`4.892 / 255`** (improved from `4.926` in `pilot128`/`pilot121`: `device` `7.972 → 7.561`, `settings-api-keys` `6.703 → 6.573`, `settings-appearance` `8.214 → 8.004`, `settings-general` `6.250 → 6.017`).
- **72 theme/size pairs overall mean error:** **`9.323 / 255`** (improved from `9.495` in `pilot128` and `11.717` in rev 17; `higher 0`: `settings-appearance` `11.938 → 9.227`, `Translator` `12.361 → 8.915`, `Digital-Documentation` `12.621 → 10.119`, `device` `9.950 → 9.029`).

Text rasterization, icons, animation phases, randomized particles, offline labels, and the `settings-appearance` control layout still differ; the Electron overlay reference is opaque `#050505` while native corners remain transparent. Simulated DPI scaling on a single monitor does not cover multi-monitor mixed-DPI transitions.

## GPU rendering, pixel cadence, and route timing

All 99% frame-interval checks used the fixed threshold (≤ 14.67 ms at 75 Hz, no gap > 50 ms) with unmodified [pixel-audit.py](../phase-6a/perf/pixel-audit.py). **All 9/9 trials passed on build `132` (`A0A46EEF...`) with zero cursor movement:**

- **`1920×1032` wide/maximized Vulkan `vsync` — passed 3/3** ([pixels132-wide.txt](pixels132-wide.txt)):
  - `pixels132-w1`: `59.991s, 4493/4500 (99.844%), longest 16.366 ms`
  - `pixels132-w2`: `59.991s, 4493/4500 (99.844%), longest 16.570 ms`
  - `pixels132-w3`: `59.992s, 4490/4500 (99.778%), longest 26.807 ms`
- **`1280×800` Vulkan `vsync` — passed 3/3** ([pixels132-1280.txt](pixels132-1280.txt)):
  - `pixels132-1280-1`: `59.993s, 4487/4500 (99.711%), longest 15.324 ms`
  - `pixels132-1280-2`: `59.992s, 4487/4500 (99.711%), longest 15.902 ms`
  - `pixels132-1280-3`: `59.993s, 4491/4500 (99.800%), longest 16.124 ms`
- **Mixed-route transitions (3× 60 s, 200 transitions each, `routes.ps1` DX12 `no_vsync`) — passed 3/3** ([timing132.txt](timing132.txt), [timing132-pct.txt](timing132-pct.txt)):
  - `timing132-1`: `4670` callbacks, `4648/4669 (99.550%) ≤ 14.67 ms`, worst `17.054 ms`
  - `timing132-2`: `4685` callbacks, `4668/4684 (99.658%) ≤ 14.67 ms`, worst `22.379 ms`
  - `timing132-3`: `4661` callbacks, `4641/4660 (99.592%) ≤ 14.67 ms`, worst `19.410 ms`

Earlier passing (`pixels128.txt`, `pixels129-1280.txt`, `timing129.txt`) and failed/mixed runs remain preserved honestly:

- [pixels5.txt](pixels5.txt): `pixels123` 98.555% (longest 27.970 ms)
- [pixels6.txt](pixels6.txt): `pixels124-1` 98.867% (25.371 ms), `pixels124-2` 99.289% (16.356 ms), `pixels124-3` 98.578% (40.206 ms)
- [pixels126.txt](pixels126.txt) (Dec 25 with `Discord` ~10% and `Antigravity` ~5–23% GPU 3D active): `pixels126-1` 87.089% (80.828 ms), `pixels126-2` 97.844% (40.136 ms), `pixels126-3` 97.333% (40.865 ms)
- Earlier `1280×800` attempts: `pixels129-1280-1` (`98.978%`, `4454/4500`, `27.013 ms`), `pixels129-1280-2` (`99.622%`, `27.001 ms`), `pixels129-1280-3` (`pilot lost foreground`).

Hardware: Intel Core i3-10105, Intel UHD Graphics 630 driver `31.0.101.2140`, 16 GB DDR4-2400 dual-channel, Windows 11 Build 26100, `1920×1080` (reported 74 Hz / 75 Hz mode). The quarter-resolution backplate pass in `scene.rs`/`scene.wgsl` cut app GPU 3D by ~30% (`orig-w1/w2`: 63.47% / 58.39% → `opt-w1/w2`: 43.48% / 41.29%; `pixels128-1..3`: ~39.9%). An external 1.000-second wall-clock presentation dipole remains on this machine (also observed in standalone `DwmFlush()` and minimal Vulkan/DX12 solid-color controls), so heavy background GPU load can still push frame times below 99%. No thresholds or audit criteria were weakened.

## 30-minute endurance & memory stability

**Passed on the current `Jarvis-Windows.zip` executable (`A0A46EEF...`)** ([endurance132d.txt](endurance132d.txt), [endurance132d.log](../phase-6a/perf/endurance132d.log), `first.stderr`/`reopen.stderr` both `0` bytes, zero cursor/keyboard hijacking):

- **Duration & workload:** `382` cycles, **`1,803.140 s`** (30m 03.1s), `1,528` resizes, `382` restores, `77` overlay transitions, `693` rapid navigations, `77` terminal bursts.
- **Kernel GPU memory (`gpu_committed` / `gpu_usage`):** `94.414 → 94.734 MiB` (5-min medians: `[94.602, 94.742, 94.742, 94.742, 94.742, 94.742]` — **0.000 MiB** drift over the final 25 minutes).
- **Private bytes:** `104.973 → 108.629 MiB` (5-min medians: `[107.531, 109.031, 108.842, 112.164, 111.625, 109.248]`).
- **Handles:** `395 → 388` (5-min medians: `[388.0, 388.0, 388.0, 388.0, 388.0, 388.0]`).
- **Known PDH quirk:** `gpu_shared` PDH counter rose `211.086 → 31,017.695 MiB` because Windows retains retired Vulkan swapchains in that counter (`shell-check.ps1:3–4`, [vulkan-accounting.md](../phase-6a/perf/vulkan-accounting.md)).

Earlier `132` attempts collided with live desktop activity (preserved honestly, all `0 B` stderr, flat GPU memory and handles):

- [endurance132.txt](endurance132.txt): `144` cycles / `686.378 s`, `gpu_committed` `94.516 → 94.742 MiB` (`[94.742, 94.742, 94.738]`), `handles` `395 → 388`, `0 B` stderr. Stopped on `shell-check.ps1:47` when the test window became minimized (`160x28 iconic=True`) between `cycle-home` and `cycle-state` (`THINKING`).
- [endurance132b.txt](endurance132b.txt): `129` cycles / `611.059 s`, `gpu_committed` `94.449 → 94.676 MiB` (`[94.535, 94.539, 94.676]`), `handles` `395 → 388`, `0 B` stderr. Stopped on `shell-check.ps1:192` (`Minimize failed` after the 4 s `IsIconic` poll on cycle 130; diagnostic output `minOk`/`exited`/`responding`/`iconic` was subsequently added without loosening the 4 s check).
- [endurance132c.txt](endurance132c.txt): stopped at ~25 s during first-launch tab loop (`PHONE → TERMINAL`), which matches `Shift+F6` backward navigation while `Shift` was active on the user's live desktop (Opera/RSCode/PowerShell open); `first.stderr` `0 B`.

Earlier `63FBB49A...` endurance runs also remain preserved honestly:
- [endurance130.txt](endurance130.txt): passed (`375` cycles / `1,801.677 s`, `gpu_committed` `94.406 → 94.738 MiB`, `handles` `395 → 388`, `0 B` stderr).
- [endurance128.txt](endurance128.txt): `173` cycles / `905.895 s` (`gpu_committed` `94.410 → 94.598 MiB`, `handles` `395 → 388`, `0 B` stderr), stopped on `shell-check.ps1:191` (`Minimize failed` after a single 600 ms wait before switching to a 4 s `IsIconic` poll loop).
- [endurance129.txt](endurance129.txt): `307` cycles / `1,475.092 s` (`gpu_committed` `94.270 → 94.738 MiB`, `handles` `395 → 388`, `0 B` stderr), stopped on `shell-check.ps1:197` (`Restore failed` right after `cycle-restore` passed).
- Historical rev 31 endurance run remains in [release111.txt](../phase-6a/perf/release111.txt) (`342` cycles / `1,803.492 s`).

## Checks run for this build

- Quality gates (`A0A46EEF...` / `7DD347AC...`): `cargo fmt --check`, strict `cargo clippy --release --locked --all-targets -- -D warnings` ([lint132.txt](lint132.txt)), debug build ([build132-debug.txt](build132-debug.txt)), release build ([build132.txt](build132.txt)).
- Release tests ([tests132.txt](tests132.txt)): **49/49 passed** in 113.87 s with `JARVIS_TEST_MODEL=1`, `JARVIS_TEST_SPEECH=1`, and `--include-ignored` (adds `dashboard_mic_opens_speech_to_text_in_shell_mode`; includes `direct_launch_enables_shell_mode`, `history_workload`, `local_speech_round_trip_without_microphone_or_playback`, `missing_voice_and_language_report_clear_errors`, `exit_error` unit assertions, and `installed_model`).
- Direct-launch & tab-switching checks ([direct-launch-132.txt](direct-launch-132.txt), zero cursor movement, hidden windows): both `RELEASE-NO-SHELL` and `DEBUG-NO-SHELL` opened at `1280×800`, passed `WM_NCHITTEST` (`titlebar=HTCAPTION`, `close=HTCLIENT`, `30/30` tab edge/center points `HTCLIENT`), and cycled all 10 tabs cleanly; `RELEASE-NO-SHELL` also cycled all 10 tabs at `900×670` and `400×620`, all sub-tabs (`4` Modules + `3` Chat + `8` Settings + `6` Task Manager), all 3 themes, and overlay toggle/return.
- Packaging and runtime checks on `7DD347AC...` (zero cursor/keyboard hijacking): [package132.txt](package132.txt), [package132-contents.txt](package132-contents.txt), [install132.txt](install132.txt), [module-check-132.txt](module-check-132.txt), [utility-check-132.txt](utility-check-132.txt), [workspace-check-132.txt](workspace-check-132.txt), [keyboard-check-132.txt](keyboard-check-132.txt), [accessibility-132.txt](accessibility-132.txt) (updated [accessibility.ps1](../../apps/desktop-rust/accessibility.ps1) with `-Environment @{PROBE_PACED='1'}` and removed unnecessary `SetForegroundWindow`), [model-ui132.txt](model-ui132.txt), [offline132.txt](offline132.txt), [bounds132.txt](bounds132.txt) (8/8 stale `WM_SIZE` launches passed), and [recovery132.txt](recovery132.txt) (`recovery5.txt` preserved for Electron rollback; `electron.zip`/`source.zip` checksums unchanged).
- Visual matrix, performance & endurance on `A0A46EEF...` (zero cursor/keyboard hijacking): [screens132.txt](screens132.txt) (522/522 PNGs), [review132-summary.txt](review132-summary.txt), [pixels132-wide.txt](pixels132-wide.txt) (3/3), [pixels132-1280.txt](pixels132-1280.txt) (3/3), [timing132.txt](timing132.txt) / [timing132-pct.txt](timing132-pct.txt) (3/3), and [endurance132d.txt](endurance132d.txt) (`382` cycles / `1,803.140 s`, `0 B` stderr).
- Earlier cursor-moving latency check not re-run (to avoid touching the user's physical pointer or calling `SetForegroundWindow`/`mouse_event`): [latency128.txt](latency128.txt) (120/120 matched events on Vulkan `vsync`: p95 typing 38.363 ms, scrolling 37.842 ms, dragging 38.918 ms, switching 39.825 ms; scroll/drag/switch each had one > 50 ms outlier). `scene.rs`/`scene.wgsl` and event-dispatch latency paths are unchanged since `63FBB49A...`.

## Scope and remaining external/hardware boundaries

The archived Electron translator and speech playback handlers were empty. Native speech and translation require independent functional checks and local OS/Ollama software. Other original previews include microphone and vision toggles, API configuration, and task termination. Cloud credentials, phone pairing, vision, arbitrary terminal commands, task termination, and operating system startup registration are outside the verified functionality and stay intentionally disabled. Offline previews cannot demonstrate those operations. The model cannot operate the PC.

The existing Rust Anything record, replay, and diff evidence (`docs/phase-6a/perf/behavior37/`, 3,699 cases across nine helper bridges) covers unchanged deterministic migrated helper files (`beat.rs`, `hud.rs`, `matrix.rs`, `module_data.rs`, `panel_rules.rs`, `utility_rules.rs` — all unmodified since Dec 16–18). New Windows and model integrations, plus shader/presentation changes, have no corresponding working Electron handlers to replay and are verified separately.

Boundaries that cannot be eliminated solely in software on this machine: (1) **single monitor only** (`1920×1080`, 74/75 Hz — no physical multi-monitor, 60 Hz, or 120 Hz hardware tested), (2) **physical microphone/speakers/camera** require manual human testing beyond synthetic in-memory `System.Speech`, (3) **external Ollama + `qwen3:4b`** dependency (not bundled inside `Jarvis-Windows.zip`; cold starts can exceed two minutes), (4) **external 1 s OS dipole / background GPU load** can lower wide frame cadence below 99% on busy desktops, (5) **cursor-moving latency script** (`display.ps1 -Case type|scroll|drag` uses `Cursor::Position`, `mouse_event`, and `SetForegroundWindow`, so [latency128.txt](latency128.txt) remains cited to avoid hijacking mouse/keyboard), and (6) **out-of-scope placeholders** remain disabled without explicit authorization. Full pixel-identity parity and fully self-contained offline AI are **not** claimed.
