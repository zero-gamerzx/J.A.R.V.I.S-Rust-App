# Phase 4B · Chat and workspaces

This batch covers Chat and its three modes. Run the native preview from apps/desktop-rust with `cargo run --release --locked -- --shell` and choose Chat. Close the preview to return to Electron. The native preview runs separately. Chats, panel state and drafts exist in memory only. No service, folder, command, terminal or activity integration was enabled.

## Controls and checks

- F4 cycles Normal Chat, Code Workspace and Cowork. F3 toggles Files in Code or Activity in Cowork. F8 toggles Terminal in Code. Electron uses fixed panel widths and a fixed terminal height. At narrow widths the native side panels collapse to status lines.
- F9 focuses the composer. Send reports offline. New clears the current sample session and draft. F7 populates 1,000 synthetic messages. Search filters locally. Page Up and Page Down navigate pages of 20. Home and End jump within the current page outside text fields.
- Select source or F5 on the first result opens read-only Markdown. Select and copy there, then use Escape to return. Rendered Markdown is a preview. No links launch external applications.
- [Keyboard log](keys2.log) records state through Windows UI Automation window titles, with no message text. [Rust tests](test-final.log) include read-only editing, empty results, Unicode search and independent state. [Clippy](lint2.log) checks all targets and features. Screen reader output, clipboard transfer and mixed-DPI hardware were not verified.

## Behavioral comparison

[Extracted TypeScript search predicate](behavior/chat.ts) · [Inputs](behavior/inputs.jsonl) · [Recording](behavior/record.txt) · [Replay and diff](behavior/diff.txt) · [Gate](behavior/gate.txt)

The local Rust Anything CLI analyzed the isolated predicate and generated a N-API bridge. The Rust port copies the native string rules with a bridge wrapper. Exact replay matched 7 of 7 cases. All 50 fresh and 50 perturbed inputs matched with seed 846615663. The first gate flagged formatting. Formatting the bridge and repeating the gate passed. Doctor reported missing assistant integrations. Direct CLI commands worked. The gate covers the predicate only.

## Visual comparison

[Contact sheet](review.jpg) · [Measured differences](comparison.txt) · [Source selection](review/source.png) · [Minimum Chat](review/min-0.png) · [Minimum Code](review/min-1.png) · [Minimum Cowork](review/min-2.png)

The first three rows pair the settled Phase 0 Electron views on the left with native DX12 on the right. The last row shows two native pages. The original Chat capture caught an outgoing transition. Normal Chat provides the settled baseline. Mean absolute RGB channel differences across 1920 × 1032 were 5.06 for Normal Chat, 4.88 for Code and 5.17 for Cowork on a 0–255 scale. The background pose, typography, icons, offline wording, sample control, composer and empty panel details differ. These measurements do not establish pixel equality.

## Reproduction

From apps/desktop-rust in PowerShell use fresh trial names. Capture screenshots and run keyboard checks separately from timing.

~~~powershell
cargo fmt --check
cargo test --locked --release
cargo clippy --locked --release --all-targets --all-features -- -D warnings
cargo build --release --locked
./workspace-check.ps1 -Trial keys3
./workspace-capture.ps1 -Trial visual2
1..3 | ForEach-Object { ./benchmark.ps1 -Shell -Workspace -Resources -Paced -Wide -Mode no_vsync -Seconds 60 -Trial "repeat-$_" }
~~~

The analysis scripts compare.py and timing.py read the saved review and tour directories. Adjust those paths for new runs.
## Restoration evidence

[Before](review/bottom.png) · [After](restore/restored.png) · [Observed route](restore/restored-states.txt)

The first timed capture in review/restored.png caught Cowork before the final switch. The replacement capture waited for all four title states using `./workspace-capture.ps1 -Trial restore -RestoreOnly`. Below row 149, zero pixels changed by more than 20 in any RGB channel after the round trip. The top and bottom positions differed at 56,726 pixels using the same criterion.

## Performance

[Six runs](timing.txt) · [DX12 navigation log](tour-1/dx12-wide-no_vsync-paced-pages.txt) · [Vulkan navigation log](tour-1/vulkan-wide-no_vsync-paced-pages.txt)

Three 60-second paced runs per backend at 1920 × 1032, targeting 75 Hz. Each run recorded 11 route checks while cycling Normal Chat with 1,000 samples, empty Code and empty Cowork. The callback interval budget was 14.67 ms.

| Backend | Within budget | Worst interval | Over 50 ms | Mean GPU 3D by run |
| --- | --- | --- | --- | --- |
| DX12 | 99.556–99.756% | 22.443 ms | 0 | 65.27–66.82% |
| Vulkan | 99.623–99.956% | 19.444 ms | 0 | 73.73–74.82% |

These redraw callbacks are a proxy. Physical presentation and input latency were not measured. Short runs do not resolve the Phase 3 private memory and callback findings. The sample is loaded before measurement. History parsing time is excluded.

Phase 4B awaits review. Phase 4C remains paused.
