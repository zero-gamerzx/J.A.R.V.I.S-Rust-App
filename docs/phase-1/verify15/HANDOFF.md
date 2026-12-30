# Phase 1 review · 15 December 2026

**Under review. Keep Electron shipping.** Retain paced Iced/wgpu DX12 provisionally. Vulkan is competitive and had lower synthetic input p95 in this sample. Neither backend has verified physical presentation timing. No caller switches, Electron edits or data migration. Phase 2 requires separate explicit authorization.

## Behavior

[Fixture](behavior/ring.ts) copies the original calculation with a local structural type. [Inputs](behavior/inputs.jsonl) cover eleven one-hot states and a 25% idle, 75% thinking blend. [Rust](behavior/rust/ring-rs/src/port.rs) is isolated from the shader, which still uses the idle coefficient. The N-API bridge is for testing only.

Rust Anything c0f1d52f3e375e5676adbfe7e00ad9a233e22388 built locally with cargo build --locked --bin rust-anything. [Doctor](behavior/doctor.txt) and [source analysis](behavior/source.txt) preceded the isolated bridge. A disposable copy returning 0.25 [failed exact diff](behavior/negative.txt) with exit 1 and 11 mismatches. The first real port passed recorded cases but [failed 40/44 fresh cases](behavior/initial-gate.txt) on special numbers. Decoding the wire tags for signed zero, infinities and NaN fixed the failing seed. [Final gate](behavior/gate.txt) passed 12/12 recorded, 16/16 lines, 44 fresh, zero perturbed, six excluded outside declared types. Exact comparison, no tolerance. No full renderer, animation or invalid object coverage.

To replay from the repository root in PowerShell, use the saved crate. For a fresh recording copy ring.ts and inputs.jsonl into an empty folder and run the commented generation commands before restoring the saved port.rs.

```powershell
$ra = "$PWD/.data/rust-anything/target/debug/rust-anything.exe"
& $ra doctor
& $ra analyze apps/desktop/src/components/dashboard/holographic-core
Set-Location docs/phase-1/verify15/behavior
& $ra analyze .
# & $ra bridge . ring.ts --kind napi
# & $ra record rust/ring-rs --count 0 --inputs inputs.jsonl
& $ra build rust/ring-rs
& $ra diff rust/ring-rs
& $ra gate rust/ring-rs --held-out-seed 378991606
```

## Visual review

[Compact](compact-review.png) and [wide](wide-review.png) show Phase 0 and Rust above a 50% overlay and 4× difference. Raw [compact](compact-diff.png) and [wide](wide-diff.png) deltas are unamplified. At 900×670 the call strip moved up 22 px and the shader center moved left 16 and down 11 px. [Before](../repeat15/compact-review.png) and [after](compact-overlay.png) show improved alignment. Mean absolute RGB channel error fell from 6.106 to 5.655. At 1920×1032 it measured 5.494 against the earlier documented 5.60. Pixels with any channel off by more than 24 were 4.40% and 4.59% respectively.

The fixed five-second Rust pose repeated exactly on DX12 at both sizes and across the wide Vulkan series within that backend. Phase 0 screenshots have independent clocks and particles. The sphere density, ring orientation and glow, particle connections, glass blur, text weight, title controls, compact tab clipping and wide panel details still differ. No matching seeded start/mid/end transition sequence, all-theme review or physical motion sign-off. See [visual measurements](visual.txt).

## Timing

Intel UHD 630, 1920×1080 desktop, 96 DPI, nominal 75 Hz (Windows integer report 74). Paced no_vsync, 1920×1032 client, three-second warmup. [Full results](comparison.txt) and [matched series](series.txt) measure redraw callbacks. The 600 s DX12 window recorded 44,991 callbacks from 3.009 to 603.000 seconds. All 113 [samples](dx12-wide-no_vsync-paced-resources.csv) showed the correct size and restored state. Mean process CPU 1.16%, highest 3D engine averaged 53.9%. Minute 2 to 10 medians rose from 98.24 to 102.34 MiB working set and 76.61 to 78.93 MiB private. The trace retains timestamps.

| Trial | Redraw p95 ms | Max ms | Within 1.1 periods |
| --- | ---: | ---: | ---: |
| DX12 600 s | 13.730 | 58.792 | 99.709% |
| Vulkan 30 s, no resource sampling | 13.761 | 15.483 | 99.288% |
| DX12 3 × 60 s | 13.621–13.653 | 14.789 | 99.978–100% |
| Vulkan 3 × 60 s | 13.636–13.647 | 14.500 | 100% |

One long-run gap exceeded 50 ms. Attribution and displayed frames are unknown. All six matched dashboard trials had 11 valid size/state samples each. Other workloads and refresh rates remain unqualified. Synthetic F8-to-desktop-pixel p95 across 20 events each was 27.15 ms DX12 and 14.06 ms Vulkan. Physical typing, drag, scroll, switching, startup, comparative Electron idle cost and stall attribution remain open.

[Dashboard UIA](input.txt) exposed zero descendants. [Separate native controls](accessibility.txt) exposed two edit fields with MSAA names and value round trips including multilingual text, with UIA ValuePattern unavailable. Live screen reader output, IME, alternative scales and monitor transitions remain unverified. Earlier terminal, route, caret and speech experiments remain documented in the [phase notes](../README.md).

## Reproduction and rollback

From apps/desktop-rust use the [README](../../../apps/desktop-rust/README.md) with a **fresh** trial name. [Checks](final-checks.txt) passed fmt, three release tests and strict Clippy. Windows locked the earlier executable in an existing preview. Its binary was renamed jarvis-preview-12088.exe in target/release to preserve that session. [Locked rebuild](rebuild.txt) succeeded. Use ./preview.ps1 -Wide or -Compact.

```powershell
cargo fmt --check
cargo test --release --locked
cargo clippy --locked --release --all-targets -- -D warnings
cargo build --release --locked
foreach ($i in 1..3) {
  ./benchmark.ps1 -Paced -Wide -Mode no_vsync -Seconds 60 -Trial "fresh-$i" -Resources
}
./window-check.ps1 -DurationSeconds 1800
```

Run python series15.py and python review15.py from docs/phase-1 for saved trials. The benchmark guard rejects reused named outputs. For rollback close only the test previews and launch Electron normally. To undo the compact refinement restore 56 px bottom padding in ui.rs and the prior compact shader offset (0,7) in scene.wgsl. The PowerShell harness and evidence are independent of the shipping app. Preserve pre-existing uncommitted work and interrupted endurance artifacts.

## Stability

[Completed trace](stability3.txt) · [Summary](stability-summary.txt) · [GPU samples](gpu-memory3.csv)

The successful DX12 test ran 1,803.92 seconds. All 357 cycles completed with 1,785 resizes, 357 minimize/restore pairs and 72 separate overlay launches, resizes and Escape exits. Only 96 DPI was observed. F2, F3 and Escape were posted to the dashboard as synthetic stress. Page contents, stale frames and listener lifetimes were not instrumented. Overlay launches use separate processes, not in-process toggles.

Private bytes rose from 111.1 to 123.7 MiB with redraw tracing off. Median private memory across the first and last 25 cycles rose from 111.89 to 123.25 MiB. Median handles went from 397 to 393. The 119 Windows GPUProcessMemory samples for the main PID started 29 seconds after launch, at roughly 15-second intervals. Summed SharedUsage medians across the first and last 20 samples were 89.31 and 87.05 MiB. These counters do not enumerate live GPU objects. Investigate private allocation growth before acceptance. No confirmed leak or stability sign-off.

First attempt stopped after 260 cycles when the overlay window lookup failed. The next stopped after five cycles on a minimized 160×28 overlay. Both partial logs remain as stability.txt and stability2.txt. The revised harness polls startup and checks window state before overlay resize. The final run needed zero corrective restores. The original preview was restored after testing. No additional probes remained.

Execute python stability.py from this folder to recheck counts. Keep Phase 1 open for allocation profiling, presentation timing, accessible dashboard controls, mixed DPI and motion review. Stop pending user review.
