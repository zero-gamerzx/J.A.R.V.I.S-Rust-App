# Phase 4D · Modules and Phase 4 inventory

[Interactive comparison](review.html) · [Desktop comparisons](review.jpg) · [Scratchpad](review/notes.png) · [Keyboard results](verify.log) · [Shell regression](shell.log)

## Native preview

Run `cargo run --release --locked -- --shell` from apps/desktop-rust. Choose Modules. Close the native preview and launch Electron normally to return. The native application remains separate. This batch does not import profiles or persist module content.

F4 switches modules, F9 focuses an available editor or search field and Page Up / Page Down scroll the outer page. At narrow widths the module sidebar becomes a picker. F7 acts on the current module. F5 shows service availability or advances the documentation topic. Escape dismisses a service notice, clears a search or leaves the scratchpad. The scratchpad retains its draft in memory when closed.

| View | Implemented behavior | Limits |
| --- | --- | --- |
| [Text-to-Speech](review/Text-to-Speech.png) | Editable text, five voice labels, three sliders, four prompts, character and word counts, copy and clear. F7 cycles prompts. | Voice labels come from Electron. No voice enumeration or synthesis. Pause and Stop remain disabled while idle. |
| [Speech-to-Text](review/Speech-to-Text.png) | Ten dialects, idle monitor and transcript, continuous dictation toggle via F7. | Start reports unavailable. No recording, permission prompt or background job. Empty transcript actions are disabled. |
| [Translator](review/Translator.png) | Twelve languages, editable input, four samples and paired language and buffer swap via F7. | The initial Spanish sample is static. Translate and Speak report unavailable. Changing a language does not generate a new translation. |
| [Digital Documentation](review/Digital-Documentation.png) | Original four manual sections, search across title, summary and content, F7 scratchpad, selection and explicit clipboard copy. | The manual describes Electron. Scratchpad changes are session-only. Download is disabled under the Phase 4 file-access boundary. |

The service handlers in Electron are stubs. The preview shows their unavailable state and does not initiate microphone, audio, model, network or filesystem operations for these controls. No external action needs cancellation. Clipboard copy runs on explicit clicks only. Clipboard contents and assistive-technology output were not tested.

## Evidence

[Extracted rules](behavior/modules.ts) · [Inputs](behavior/inputs.jsonl) · [Recording](behavior/record.txt) · [Diff](behavior/diff.txt) · [Verification gate](behavior/gate.txt)

Rust Anything analyzed the extracted documentation predicate, UTF-16 length and ECMAScript word count. The local N-API bridge uses the native string rules. Replay matched 10 recorded inputs, 149 fresh and 122 perturbed inputs with seed 846615665. The [doctor report](behavior/doctor.txt) lists missing assistant integrations. Direct CLI execution worked. This verification covers three pure rules only.

[Release tests](test-final.log) · [Clippy](lint-final.log) · [Comparison results](comparison.txt)

The Windows keyboard check uses isolated settings and reads title state without exposing editor contents. It covers preset selection, focus, typing, switching while editing, continuous dictation, offline dismissal, language swaps, documentation selection, scratchpad entry and exit, empty search and restored text. The shell check now expects frame progression while Modules is visible because the network backdrop is animated. Minimized, suspended and overlay checks retain their idle expectations.

## Appearance

The comparison sheet pairs settled Phase 0 references on the left with native DX12 on the right. The viewer includes a crossfade and RGB differences. Keep the Phase 0 and 4D directories together. The initial captures used default control colors. The first tint was too dark, so the last pass reduced it and changed preset widths. Full-frame mean absolute differences per RGB channel at 1920 × 1032 follow. Lower values indicate closer pixel agreement.

| Module | Initial | Dark tint | Revised | 400 × 620 |
| --- | ---: | ---: | ---: | --- |
| Text-to-Speech | 10.222 | 12.464 | 8.409 | [Capture](review/min-Text-to-Speech.png) |
| Speech-to-Text | 9.328 | 10.988 | 6.809 | [Capture](review/min-Speech-to-Text.png) |
| Translator | 10.974 | 13.464 | 9.547 | [Capture](review/min-Translator.png) |
| Digital Documentation | 11.155 | 13.219 | 9.852 | [Capture](review/min-Digital-Documentation.png) |

Differences remain in network pose, blur, typography, icon coverage, action labels, header alignment and panel sizing. Compact views stack the controls. The metrics do not establish pixel equality. The other themes, all DPI combinations and transition recordings were not revalidated for this batch.

## Phase 0 checklist reconciliation

This inventory links the prior evidence and identifies the remaining limits. Earlier results were not all rerun during 4D.

| Phase 0 area | Evidence and boundary |
| --- | --- |
| Window and navigation | [Shell](../phase-2/README.md) and [4D regression](shell.log). All ten tabs, overlay, maximize, resize, minimize, resume and reopen. Physical multi-monitor recovery remains unverified here. |
| Dashboard and HUD | [Dashboard prototype](../phase-1/README.md) and [HUD](../phase-3/README.md). Mode, model and focus controls, HUD states and chooser use preview behavior. No live capture. Phase 3 private growth of 23.28 MiB and 536.68 ms redraw gap remain unresolved. |
| Chat | [Workspaces](../phase-4b/README.md) and [panels](../phase-4c/README.md). Three modes, 1,000-message sample, source selection, keyboard toggles and scroll restoration. Panel sizes follow fixed Electron dimensions at desktop sizes. |
| Modules | Four views above. Offline actions and in-memory editing only. |
| Task Manager | [Utilities](../phase-4a/README.md). Six sections, search, empty and simulated performance views. No process control. |
| Apps, Notes and Gallery | [Utilities](../phase-4a/README.md). Search, note editing, cancellation and sample image navigation. No launching or permanent note storage. |
| Phone and Terminal | [Phone](../phase-4a/README.md) and [terminal](../phase-4c/README.md). History, manual form, Unicode grid, tab management and selector. No connection or shell. |
| Settings | [Settings](../phase-4a/README.md). Eight sections, themes, tab visibility and isolated restart checks. Preview-only persistence and simulated sensitive controls. |
| Event widgets | [Widgets](../phase-3/README.md). Weather, stock, email, image loading and error, wormhole and map use fixtures. No live event bridge or map tiles. |
| Common components | [Shell](../phase-2/README.md), [utilities](../phase-4a/README.md), [explorer and feed](../phase-4c/README.md). Native selectors, title bar, dialogs, tree and sample activity. Loading skeletons and interrupted transitions do not have exhaustive frame-by-frame evidence. |

## GPU and redraw evidence

[Six release runs](timing.txt) · [DX12 delays](tour-3/dx12-wide-no_vsync-paced-delays.csv) · [DX12 route](tour-3/dx12-wide-no_vsync-paced-pages.txt) · [Vulkan route](tour-3/vulkan-wide-no_vsync-paced-pages.txt)

The release benchmark ran three 60-second trials per backend at 1920 × 1032 on Intel UHD Graphics 630. Timing ran separately from screenshot comparisons. Each trial checked 11 titles and cycled the four modules. The target at 75 Hz allows 14.67 ms per callback interval.

| Backend | In budget by trial | Worst interval | Intervals over 50 ms | Mean 3D utilization range |
| --- | --- | ---: | ---: | ---: |
| DX12 | 99.889%, 99.933%, 99.933% | 48.404 ms | 0 | 58.09–58.64% |
| Vulkan | 100%, 99.956%, 99.978% | 15.061 ms | 0 | 65.55–66.55% |

All six runs met the redraw proxy target. Each DX12 maximum fell 49–73 ms before the third recorded title check. Trial 3 recorded a 39.147 ms tick-to-update delay near 17.248 seconds. The timing alone cannot establish causality. Callback traces exclude initial warmup. Physical presentation, input-to-screen latency and long-duration stability remain open.

## Reproduction

From apps/desktop-rust use fresh trial names. Run visual and performance checks separately.

~~~powershell
cargo fmt --check
cargo clippy --release --locked --all-targets --all-features -- -D warnings
cargo test --release --locked
cargo build --release --locked
./module-check.ps1 -Trial replay
./module-capture.ps1 -Trial replay-images
./shell-check.ps1 -Trial modules-replay
1..3 | ForEach-Object { ./benchmark.ps1 -Modules -Shell -Paced -Wide -Resources -Mode no_vsync -Seconds 60 -Trial "repeat-$_" }
~~~

The comparison and timing scripts use the archived trial names. The viewer script syntax and image paths were checked. Browser interaction was not independently exercised.

Phase 4D awaits review. Phase 5 has not started.
