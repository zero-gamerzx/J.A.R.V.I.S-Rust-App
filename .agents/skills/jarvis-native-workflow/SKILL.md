---
name: jarvis-native-workflow
description: >-
  Project-specific build, test, visual-parity, GPU-cadence, packaging, and recovery
  workflow for J.A.R.V.I.S. native Windows desktop (apps/desktop-rust). Use whenever
  modifying, testing, benchmarking, packaging, or documenting J.A.R.V.I.S.
---

# J.A.R.V.I.S. Native Workflow

## Current Status & Key Docs

Read before editing:
- `docs/native-parity/README.md` and `docs/native-parity/SHA256SUMS.txt`
- `apps/desktop-rust/README.md`

## Standard Verification Gates

Run from `apps/desktop-rust` unless noted:

1. **Format & lint:**
   - `cargo fmt --check`
   - `cargo clippy --release --locked --all-targets -- -D warnings`
2. **Release build & tests:**
   - `cargo build --release --locked --bin jarvis-probe`
   - Set `$env:JARVIS_TEST_MODEL='1'; $env:JARVIS_TEST_SPEECH='1'` and run `cargo test --locked --release -- --include-ignored` (cold Ollama start can exceed 2 minutes)
3. **Visual parity (separate from GPU perf):**
   - `pwsh -NoProfile -File ./matrix.ps1 -PresentMode vsync -Backend vulkan -ParkWindow -Trial <fresh-name>` (6 sets × 87 = 522 PNGs in `docs/phase-5/<fresh-name>/`)
   - Compare against `docs/phase-5/pilot121/` and `docs/phase-0/` references; inspect outlier rows honestly.
4. **GPU cadence & input latency (separate from visual parity):**
   - `python ./pilot/active-display.py pwsh -NoProfile -File ./pilot/display.ps1 -Binary target/release/jarvis-probe.exe -PresentMode vsync -Backend vulkan -Case cadence -Wide -VerifyPixels -Seconds 60 -Trial <fresh-name>`
   - Audit with unmodified `python ../../docs/phase-6a/perf/pixel-audit.py <trials...>` (75 Hz: ≤ 14.67 ms, ≥ 99%, max ≤ 50 ms).
   - Input latency: `-Case type|scroll|drag|switch -Count 30`, then `python ../../docs/phase-6a/perf/display.py <trials...>`.
   - Record background GPU 3D usage (`\GPU Engine(*engtype_3D)\Utilization Percentage`) when diagnosing stalls. Never close user apps.
5. **Packaging & checksums:**
   - `pwsh -NoProfile -File ./release/package.ps1`
   - Verify extracted ZIP contents and confirm `Jarvis.exe == Jarvis.sha256 == target/release/jarvis-probe.exe`.
   - Verify `.data/phase-6b/electron-original/electron.zip` and `.data/phase-6c/source.zip` match recorded SHA-256 values.
   - Update `docs/native-parity/SHA256SUMS.txt`.
6. **Runtime & functional checks (use fresh `-Trial` names so old evidence stays intact):**
   - `pwsh -NoProfile -File ./release/check.ps1`
   - `pwsh -NoProfile -File ./module-check.ps1 -Trial <fresh>`
   - `pwsh -NoProfile -File ./utility-check.ps1 -Trial <fresh>`
   - `pwsh -NoProfile -File ./workspace-check.ps1 -Trial <fresh>`
   - `pwsh -NoProfile -File ./keyboard-check.ps1`
   - `pwsh -NoProfile -File ./accessibility.ps1` (requires `pwsh`, not WinPS 5.1)
   - `pwsh -NoProfile -File ./model-check.ps1` (tests installed ZIP with Ollama `qwen3:4b`)
   - `pwsh -NoProfile -File ./recovery-check.ps1 -Trial <fresh>` (seed `fresh.json`, `record.json`, `invalid.json`, `unsupported.json` from `docs/phase-5/recovery38/`)

## Known Gotchas

- `apps/desktop-rust/src/` is untracked in git — always back up files manually before ablation experiments, and touch `LastWriteTime` when restoring so Cargo recompiles.
- `display.exe` DXGI desktop duplication shifts ~18% GPU 3D load into `dwm.exe` on Intel UHD 630.
- `scene.rs`/`scene.wgsl` uses a quarter-res offscreen backplate (`bg_pixel` + `bg_blit`, `BlendState::REPLACE`) riding on the existing `StagingBelt` encoder — do **not** replace `StagingBelt` with `Queue::write_buffer` on DX12 (Intel DX12 retained 87-byte blocks per write).
- Preserve all prior failed trials honestly in `docs/native-parity/` and `docs/phase-6a/perf/`.