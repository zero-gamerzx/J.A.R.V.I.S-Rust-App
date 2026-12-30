# Phase 6B · Windows default launcher and recovery

The user authorized replacing the default after review of the [single-monitor pilot](../phase-6a/README.md). This change covers the project commands. It leaves installed shortcuts, the Electron application, Electron dependencies and existing profiles in place. Phase 6C has not started.

## Run from the repository root

| Command | Result |
|---|---|
| `npm run build` | Build the locked Rust release with Cargo |
| `npm start` or `npm run dev` | Build and launch the native Vulkan shell on Windows |
| `npm run start:electron` | Build and launch the original Electron application |
| `npm run build:electron` or `npm run dev:electron` | Use the original Vite build or development server |

The [project scripts](../../package.json) use the [native launcher](../../apps/desktop-rust/launch.mjs) and [initial profile](../../apps/desktop-rust/empty-profile.json). Rust uses `%LOCALAPPDATA%\JarvisNative\data\profile.json`. A fresh launch starts empty. There is no automatic import from the browser or pilot. For supported settings use the [copy and export procedure](../phase-5/RECOVERY.md) with a new destination and keep the original. Some tools still use offline or session-only data. Keep Electron for workflows requiring those services. Visual differences, earlier timing misses and the optional DX12 issue remain documented in the pilot report.

## Evidence

The [build](build.txt) produced SHA-256 `A90128934A92E73A6E2FD46CB56B28B2C7673EA280A81680F145D0FC88426B12`, matching the [validated executable](../phase-6a/perf/release112.txt). [Rehearsal output](rehearsal.txt) records the fresh dashboard, two imported Midnight Frost launches, exported model and voice checks, and Electron restoration. The test compared each application's saved state before and after running the other. It used synthetic data and temporary directories. To repeat on this PC run `pwsh -NoProfile -File docs/phase-6b/check.ps1` after building. See the [test script](check.ps1). The GPU and visual evidence applies to the identical Phase 6A binary.

## Rollback

Close Rust and preserve its profile before changing defaults. Run `npm run start:electron` for immediate access to Electron. To restore the old project defaults, compare the archived files with [SHA256SUMS.txt](SHA256SUMS.txt), save a separate copy of the current package.json and restore the archived package.json. The lockfile was verified unchanged. Preserve later project edits if rolling back after further development.

The machine-local archive is in `.data/phase-6b/electron-original` outside the build target. Its executable archive passed ZIP integrity checks. All 25 application files matched the pre-switch manifest, renderer distribution, assets and Electron code. The archive contains no user profile. To run the verified recovery copy independently, use PowerShell 7.4 or later from the project root with a new destination.

~~~powershell
$dest = Join-Path $env:LOCALAPPDATA "JarvisRecovery-$([guid]::NewGuid())"
./apps/desktop-rust/pilot/electron-setup.ps1 -Archive .data/phase-6b/electron-original/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C -Destination $dest
& "$dest/run.ps1"
~~~

This recovery copy uses its own empty data directory. The normal Electron command retains the original data location. Never overwrite an Electron profile with Rust JSON.
