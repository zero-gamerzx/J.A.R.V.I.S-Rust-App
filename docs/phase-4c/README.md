# Phase 4C · Explorer, activity and terminal

[Desktop comparison](review/review.jpg) · [Compact Code](compact/min-files.png) · [Compact Cowork](review/min-feed.png) · [Compact terminal](review/min-burst.png)

## Scope

Open the native preview from apps/desktop-rust using `cargo run --release --locked -- --shell`. Terminal and Code use the same in-memory tabs. The selector changes a label. Enter echoes text locally. There is no process launch, command execution, directory enumeration or activity service. Explorer and activity samples disappear on exit. The Electron project and its user profile are outside this change. Close the native preview to return to Electron.

| Surface | Controls |
| --- | --- |
| Terminal | F4 adds a tab, F5 cycles, F8 closes. F3 opens the selector. Use arrow keys and Enter or Space. F9 or a grid click focuses input. F7 adds 2,048 synthetic lines. |
| Code | Open or Insert toggles the sample tree. Arrow keys navigate. Enter and Space expand or select. Filter matches names and direct children. F3 and F8 toggle the explorer and terminal. |
| Cowork | Sample or Insert loads three events. Arrow keys navigate. Enter and Space expand one detail at a time. Refresh restores the empty feed. F3 toggles the panel. |

The terminal is an offline preview. The input is single-line and capped at 4,096 characters. Iced filters control characters on paste. The grid keeps 128 lines per tab and reflows the visible tail at grapheme boundaries. It has no PTY, ANSI interpreter or scrollback browser. At minimum width the panels stack above chat. Files are synthetic and activation selects a row only.

## Behavior and interaction

[Original predicates](behavior/panels.ts) · [Recorded inputs](behavior/inputs.jsonl) · [Replay diff](behavior/diff.txt) · [Verification gate](behavior/gate.txt)

The local Rust Anything CLI analyzed extracted TypeScript, generated a N-API bridge, recorded and replayed eight cases and compared the Rust rules. The gate matched 150 fresh and 122 perturbed inputs with seed 846615664. The three units cover folder detection, basename extraction and toggling a single expanded event. The bridge uses an empty string for no expansion. Doctor reported missing assistant integrations. Direct CLI verification worked.

[Windows keyboard checks](keys2.log) include opening and closing tabs, the shell selector, F9 focus, typed input, resize, changing pages, Enter and Space tree activation and switching activity details. Checks use window titles without input text. Rust tests cover Unicode wrapping including combining marks and joined emoji, pasted payloads, bounded output, tab identity, filters and collapsed activity. No system clipboard read or replacement was performed in testing. End-to-end Ctrl+V, screen readers and mixed-DPI hardware remain unverified.

## Visual comparison

Row one pairs [Electron](../phase-0/reference/terminal.png) with the [native terminal](review/terminal.png). Full-frame mean absolute RGB channel difference was 4.91 on a 0–255 scale at 1920 × 1032. Differences include the background pose, shell header, label and icon styling, visible close and Sample controls and inline selector. The other rows show native fixtures. Phase 0 has no populated explorer or event reference. These states were inspected separately. The compact Code capture in compact supersedes review/min-files.png after increasing the tree height to keep the selected row visible.

## Performance

[Six valid traces](timing.txt) · [DX12 delayed callbacks](tour-3/dx12-wide-no_vsync-paced-delays.csv) · [Interrupted Vulkan sample](tour-3/vulkan-wide-no_vsync-paced-resources.csv) · [Monitored rerun](repeat-vulkan/vulkan-wide-no_vsync-paced-window.csv)

On Intel UHD Graphics 630 at 1920 × 1032, each paced 60-second standalone terminal run began with sample data and requested a further 2,048 rows per resource interval. Each valid trace has 11 title checks. The 75 Hz callback target allows 14.67 ms. Rendering and functional screenshots were run separately.

| Backend | In budget by run | Worst ms | Mean GPU 3D range | Intervals over 50 ms |
| --- | --- | --- | --- | --- |
| DX12 | 100%, 100%, 99.423% | 39.530 | 59.27–61.36% | 0 |
| Vulkan | 100%, 99.978%, 99.978% | 14.710 | 68.45–69.18% | 0 |

DX12 trial 3 recorded two delayed tick deliveries near 21 seconds. Root cause remains unknown. The first attempt at Vulkan trial 3 timed out after minimization to 160 × 28 at 17.6 seconds. It is excluded. The replacement had 1,739 full-size monitor samples in the 3–63 second measurement interval. One 0 × 0 sample at process teardown after 63.4 seconds is outside that interval. Callbacks are a redraw proxy. Physical frame presentation, input latency and the earlier endurance findings remain unverified.

## Reproduction

Use PowerShell in apps/desktop-rust. Select fresh trial names and run each validation separately.

~~~powershell
cargo fmt --check
cargo clippy --release --locked --all-targets --all-features -- -D warnings
cargo test --release --locked
cargo build --release --locked
./panel-check.ps1 -Trial verify
./panel-capture.ps1 -Trial verify-images
python ../../docs/phase-4c/compare.py verify-images
1..3 | ForEach-Object { ./benchmark.ps1 -Panels -Shell -Paced -Wide -Resources -Mode no_vsync -Seconds 60 -Trial "verify-$_" }
~~~

The analysis script timing.py uses the archived trial names. [Release tests](test-final.log) · [Clippy](lint-final.log) · [Final keyboard run](final-keys.log) · [Chat regression](workspace-regression.log)

Phase 4C awaits review. Phase 4D remains paused.
