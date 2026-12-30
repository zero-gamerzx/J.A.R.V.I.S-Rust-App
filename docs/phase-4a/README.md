# Phase 4A · Utility screens and settings

Windows native preview · 16 December 2026 · Phase 4B paused

[Interactive review](review.html) · [Settings](settings.jpg) · [Notes, gallery and apps](utilities.jpg) · [Task Manager](tasks.jpg) · [Phone](phone.jpg) · [Offline samples](samples.jpg)

## Preview

In PowerShell 7.4+ from apps/desktop-rust run the following.

```powershell
cargo build --locked --release
./shell.ps1
# Alternate backend
./shell.ps1 -Backend vulkan
```

Close the preview and start Electron normally to roll back. There is no caller switch or profile import. The native preview writes changed preferences to %LOCALAPPDATA%/JarvisRustPreview/utility-v1.json on clean exit alongside its existing bounds file. Missing files use defaults. A malformed preference file disables saving to avoid replacing it. The saved fields include user designation, preset, accent, tone, opacity, tab visibility, voice, temperature, token limit and sound preference. Notes, sample data, personality draft, PIN, sample key and device fields are session-only. Use synthetic values only.

| View | Controls and scope |
| --- | --- |
| Navigation | F6 or Ctrl+Tab advances through visible tabs. Shift reverses. F5 returns to the dashboard. Page Up / Down scrolls utility lists. |
| Settings | F4 cycles the eight sections. F3 changes preset. F7 on General toggles Task Manager visibility. F7 on Appearance cycles custom accents. The checkboxes and swatches cover other visibility and palette choices. |
| Task Manager | F4 cycles six sections. F7 toggles shared sample mode for tasks, applications and gallery. Performance has two simulated charts. Process search filters synthetic rows. |
| Apps | F9 focuses search in Apps or Task Manager. The sample index has 48 entries. No executable launching. |
| Notes | F4 opens the editor. Tab advances from title to body. F7 saves a nonblank note. Up and Down select, Enter edits, Escape cancels or clears selection. Delete affects only the selected preview note. |
| Gallery | F7 enables fixtures. Enter opens, Left and Right move between three images and Escape closes. The two landscapes are local vectors. The third image is the existing offline wormhole QR. |
| Phone | F4 toggles device history and the TCP/IP form. Escape returns to history. The preview does not connect to a device. Phone has no QR in the inspected Electron source. |

No live process inspection, program execution, permissions, startup changes, OS voice changes, key storage, update checks, file searches or device commands were enabled. The vault stays locked. The nine provider fields accept masked sample text and clear on section exit. The preview does not reproduce every help paragraph, app action or platform integration. Appearance supports preset and custom shell colors and panel opacity. The renderer does not implement the complete Electron blur, secondary color and particle settings. The source mocks and offline states are the reference for this batch.

## Code and behavior checks

[State and preferences](../../apps/desktop-rust/src/utility.rs) · [Iced screens](../../apps/desktop-rust/src/utilities_view.rs) · [Pure rules](../../apps/desktop-rust/src/utility_rules.rs). Entry, subscriptions and routing changed in src/main.rs, src/shell.rs and src/ui.rs. Cargo.toml and Cargo.lock enable serde derives. The Gallery uses icons/Ridge.svg, icons/Night.svg and the existing FixtureQR.svg. The preview uses utility-capture.ps1, utility-check.ps1 and benchmark.ps1 for evidence.

[Release tests](tests.txt) passed 17/17. [Clippy](lint.txt) passed with all targets and features and warnings denied. [Keyboard log](keys2.txt) has 44 assertions across both launches using an isolated LOCALAPPDATA under the trial directory. The [first run](keys-failure.txt) found that a focused title field consumed Escape. The corrected subscription also handles captured Escape on utility screens. Keyboard tests use window messages and AutomationElement titles. These do not demonstrate screen reader coverage or hardware input latency.

[Rust Anything](behavior/gate.txt) compared three isolated expressions from Settings, Notes and Task Manager. The [recording](behavior/record.txt) contains 65 calls. [Diff](behavior/diff.txt) and the exact gate passed all 65 plus 148 fresh and 150 perturbed inputs with seed 846615663. [Source verification](verify.py) checks the bridge against the actual Rust functions, then checks the keyboard log and persisted fields. No tolerance or known differences. This verifies the expressions only.

```powershell
# From the repository root
$ra="$PWD/.data/rust-anything/target/debug/rust-anything.exe"
Set-Location docs/phase-4a/behavior
# In a fresh fixture directory with utility.ts and inputs.jsonl
# & $ra doctor
# & $ra analyze .
# & $ra bridge . utility.ts --kind napi
# & $ra record rust/utility-rs --count 0 --inputs inputs.jsonl
# Copy the reviewed src/port.rs into the generated crate before building.
& $ra build rust/utility-rs
& $ra diff rust/utility-rs
& $ra gate rust/utility-rs --held-out-seed 846615663
```

## Reproduce

From apps/desktop-rust, use fresh trial names for new evidence. The Python scripts read the original trial names and use Pillow, NumPy and OpenCV. The visual and GPU timing passes run separately. Use a 1920×1080 display with 1920×1032 work area at 96 DPI for the wide timing comparison.

```powershell
cargo fmt --check
cargo test --locked --release
cargo clippy --locked --release --all-targets --all-features -- -D warnings
cargo build --locked --release
./utility-check.ps1 -Trial keys2
./utility-capture.ps1 -Trial final
./utility-capture.ps1 -Trial revised -Review
./utility-capture.ps1 -Trial polish -Polish
foreach($i in 1..3){
  ./benchmark.ps1 -Utility -Tour -Shell -Paced -Wide -Resources -Mode no_vsync -Page "TASK MANAGER" -Seconds 60 -Trial "tour-$i"
}
./utility-check.ps1 -Trial verified
./benchmark.ps1 -Utility -Tour -Shell -Paced -Wide -Resources -Mode no_vsync -Page "TASK MANAGER" -Seconds 60 -Backends dx12 -Trial confirmed
Set-Location ../../docs/phase-4a
python verify.py
python visual.py
python timing.py
python diagnostics.py
```

## Performance trace

[Six measured tours](timing.txt) · [First DX12 route log](tour-1/dx12-wide-no_vsync-paced-pages.txt) · [First Vulkan route log](tour-1/vulkan-wide-no_vsync-paced-pages.txt)

Intel UHD 630 at nominal 75 Hz. Each 60-second release run followed three seconds of warmup. Window titles confirm the six utilities, starting with animated performance charts. Samples were enabled. The tour briefly traverses other tabs during navigation. Each run verified 11 view observations. Resource samples showed a 1920×1032 client area without minimization. Screenshots and readback were outside the measured periods.

| Backend | p95 interval across runs | Worst gap | Within 1.1 periods by run |
| --- | ---: | ---: | --- |
| DX12 | 13.77–13.80 ms | 16.61 ms | 99.800%, 99.956%, 99.933% |
| Vulkan | 13.79–13.86 ms | 23.37 ms | 99.845%, 99.978%, 99.734% |

The redraw proxy met 99% in each run with zero intervals over 50 ms. A callback can occur more often than physical presentation. These results do not measure input-to-photon latency or resolve the Phase 3 outlier and private-memory growth. No physical mixed-DPI, screen-reader or long-duration regression claim.

The six primary runs preceded the final Phone layout and API provider fields. The last check repeats the keyboard suite and one 60-second DX12 tour on the final build.

[Final confirmation](diagnostics.txt) · [Keyboard and restart results](verified.txt) · [DX12 trace](confirmed/dx12-wide-no_vsync-paced.csv)

The final run recorded 4,510 callbacks. The p95 interval was 13.89 ms and the maximum was 39.42 ms. 99.357% were within 14.67 ms. No interval exceeded 50 ms. All 44 keyboard checks passed again.

## Visual findings

[Measurements](visual.txt) compare 20 same-size reference pairs using mean absolute RGB differences on a 0–255 scale. The review uses final for baseline views, revised for Appearance and polish for the last Phone and API form updates. Phase 0 captures include transitions and random particles. These figures describe whole images and do not imply exact parity.

- Notes had the smallest difference at 4.96. New Device had the largest at 18.27. Its shorter setup text, panel height and icon treatment remain visible. The Phone archive has a smaller device card. Settings differs in card spacing, accents, provider controls, security presentation and omitted effects. Gallery uses a settled empty state where Electron captured a loading animation. The small-window samples cover Phone and Appearance only.
- The two chart poses differed by 12,017 pixels above a channel difference of 20. Page Down moved the sample index, with 135,976 such pixels changed. Two image selections produced distinct landscapes. OpenCV decoded the rendered QR as the expected reserved example.invalid URL. No link was opened.
- The comparison viewer uses relative local files. Keep the Phase 0 and 4A directories together. Its script syntax and image paths were checked. Interactive browser behavior was not independently tested.

Phase 4A stops here for review. Phase 4B has not started.

