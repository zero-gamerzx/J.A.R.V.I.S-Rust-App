# J.A.R.V.I.S. native Windows application

See [native verification](../../docs/native-parity/README.md) for the updated Windows build, offline dependencies and remaining differences. Its [checksums](../../docs/native-parity/SHA256SUMS.txt) supersede the original Phase 6C package hash.

See the [Phase 6C release guide](../../docs/phase-6c/README.md) for installation, source commands and archived Electron recovery.

## Historical rendering probe

For the [Phase 4A utility screens](../../docs/phase-4a/README.md) and [Phase 3 dashboard](../../docs/phase-3/README.md) in the [native shell](../../docs/phase-2/README.md), run `cargo build --release --locked` followed by `./shell.ps1` from this directory in PowerShell 7.4+. F4 cycles HUD states, F5 toggles focus and F7 cycles offline widgets. The probe instructions below cover Phase 1.

[Phase 1 refinement results and diagnostic commands](../../docs/phase-1/refine16/REPORT.md)

On Windows, press F1 for keyboard help, F5 for dashboard focus, F6 to cycle compute mode, F7 for Terminal and F9 for the wide dashboard transcript. Escape returns to Dashboard. The window name includes status and a local message count. Run `./keyboard-check.ps1` to verify these shortcuts.

For the refined Windows preview, run `cargo build --release --locked` followed by `./preview.ps1 -Wide` from this directory in PowerShell 7.4+. Use `-Backend vulkan` for the other renderer or `-Compact` for the 900 × 670 window. The script sets presentation options only for its child process. Launching the executable directly preserves the original synchronized mode.

## Reproduce the endurance test

Run in PowerShell 7.4+ with a fresh trial name. The long trial places its window behind other work. Keep it restored and leave its size unchanged. The input test briefly brings the test window forward for desktop pixel sampling.

```powershell
cargo build --release --locked
./benchmark.ps1 -Paced -Wide -Mode no_vsync -Seconds 600 -Trial verify -Backends dx12 -Resources
./benchmark.ps1 -Paced -Wide -Mode no_vsync -Seconds 30 -Trial verify -Backends vulkan
./benchmark.ps1 -Paced -Compact -Mode no_vsync -Seconds 3 -Trial verify
./input.ps1 -Paced -Mode no_vsync -Trial verify
./window-check.ps1
powershell.exe -NoProfile -File ./accessibility.ps1
python ../../docs/phase-1/compare.py --trial verify
```

Resource samples cover CPU time as a fraction of all logical processors, the highest Windows 3D engine utilization for this process, working set and private bytes. The sampling interval is roughly five seconds plus counter query time. The GPU counter can be unavailable. The redraw timestamps accumulate in memory during a measured run. A small increase in process memory alone cannot establish a leak. Check window size and minimized flags before interpreting the results.

The resize test checks client dimensions at the two sides of the 1024 px breakpoint, minimize and restore state, reported DPI and window responsiveness. Its polling times measure Windows state changes. They do not measure when pixels reach the display.

## Reproduce the aligned dashboard pass

Use a fresh trial name to preserve the saved measurements. These scripts open temporary probe windows. Keep the test display unobstructed during input sampling.

```powershell
cargo build --release --locked
./benchmark.ps1 -Paced -Wide -Mode no_vsync -Seconds 15 -Trial review
./benchmark.ps1 -Paced -Compact -Mode no_vsync -Seconds 2 -Trial review
./input.ps1 -Paced -Mode no_vsync -Trial review
python ../../docs/phase-1/compare.py --trial review
```

## Presentation and controls

The refined mode combines the no-vsync request with one animation tick per Windows desktop compositor cycle. A worker waits while the input thread remains free. The channel drops excess ticks instead of building a backlog. The benchmark records actual Iced redraw notifications independently of those ticks. Neither counter measures physical presentation.

F3 opens the Iced text test. F4 opens the separate Windows control experiment on the same background. The native controls are intentionally unstyled fixed-size samples. Use the dashboard tab to return when a Windows child holds keyboard focus. F4 is excluded from offscreen PNG comparisons because child windows are separate surfaces.

### Reproduce the refined trials

```powershell
./benchmark.ps1 -Paced -Mode no_vsync -Wide -Seconds 60
./benchmark.ps1 -Paced -Mode no_vsync -Compact -Seconds 3
./input.ps1 -Paced -Mode no_vsync
./caret.ps1
powershell.exe -NoProfile -File ./accessibility.ps1
python ../../docs/phase-1/compare.py --refined
```

The caret script temporarily raises the test window, sends synthetic keys only to that window and saves a small live screen crop of the test fields. Keep the window unobstructed. The accessibility test uses Windows PowerShell for the .NET Framework accessibility assembly.

Standalone Phase 1 experiment. In this directory run `cargo run --release --locked`. Add `-- --compact` for 900 × 670, `-- --wide` for 1920 × 1032 or `-- --overlay` for a transparent draggable mini window. The overlay resize control expands it once. Use the title bar to drag the dashboard and the upper-right controls to minimize, maximize or close.

The active tabs are Dashboard and Terminal. Other tabs are layout references. F2 opens the offline route canvas. Drag and scroll to pan and zoom. F3 compares single-line and multiline input. Escape returns to Dashboard or closes the overlay. F8 toggles the test patch. The three bottom icons are temporary shortcuts to the route panel, Focus and text comparison. No camera, call or microphone access. Cloud changes the core tint locally. Enter adds a local transcript line. All entries disappear on close.

## Reproduce the probes

Use PowerShell 7.4 or later on Windows after building the release executable. The commands overwrite corresponding reports in docs/phase-1. Use a separate copy to preserve the original evidence.

```powershell
cargo build --release --locked
./benchmark.ps1 -Wide
./benchmark.ps1 -Wide -Mode no_vsync
./benchmark.ps1 -Compact -Seconds 2
./benchmark.ps1 -Overlay -Seconds 1 -Backends dx12
foreach ($page in 'map','terminal','type') { ./benchmark.ps1 -Page $page -Backends dx12 -Seconds 1 }
./input.ps1 -Mode vsync
./input.ps1 -Mode no_vsync
./caret.ps1
./speech.ps1
python ../../docs/phase-1/compare.py
cargo test --release --locked
cargo fmt --check
cargo clippy --release --locked --all-targets -- -D warnings
```

The input script temporarily raises its own window and polls a single pixel in the test square. Keep it unobscured. Speech synthesis is in memory only. The comparison script requires NumPy and Pillow. No Electron installation or user data is imported. To roll back, close the probe and use the unchanged Electron launch command.

Icon paths are from Remix Icon via the project's react-icons/ri package, recolored for this prototype. See [Apache 2.0](icons/LICENSE-APACHE).
