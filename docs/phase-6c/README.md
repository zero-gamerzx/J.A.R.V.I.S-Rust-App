# Phase 6C · Native Windows release

See [native verification](../native-parity/README.md) for the updated Windows build, offline dependencies and remaining differences. Its [checksums](../native-parity/SHA256SUMS.txt) supersede the original Phase 6C package hash.

The user authorized retiring Electron from the active project after the Phase 6B rollback rehearsal. This report supersedes the Electron npm commands in earlier reports. No user profiles, desktop shortcuts or system installations were changed.

## Run the release

Extract [Jarvis-Windows.zip](../../apps/desktop-rust/target/Jarvis-Windows.zip) to a new folder. Verify the ZIP against [SHA256SUMS.txt](SHA256SUMS.txt). From the extracted folder in PowerShell 7.4 or later run the following commands.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
~~~

Close the application before running `./setup.ps1 Uninstall` from the same folder. The script removes only the matching executable. It preserves `%LOCALAPPDATA%\JarvisNative\data\profile.json`, shared with the Phase 6B launcher. The executable uses Vulkan. The ZIP has no Node, Electron or web runtime dependency. Source commands use Node and Cargo. Run `npm start`, `npm test`, `npm run package` or `npm run test:install` from the repository root.

## Changes and verification

- Retired the Electron main process, preload, React renderer, Vite and TypeScript configuration, rendered dist directory and installed web dependencies to the ignored local recovery area. The [manifest](../../package.json) and [lockfile](../../package-lock.json) have no npm dependencies. The original renderer test is archived with its implementation. Rust tests and historical comparison evidence remain.
- Compared 21 retained asset files byte for byte with the source snapshot. The historical pilot packager now uses the verified Electron backup. The native [packager](../../apps/desktop-rust/release/package.ps1), [installer](../../apps/desktop-rust/release/setup.ps1) and [smoke test](../../apps/desktop-rust/release/check.ps1) run independently.
- [Clean locked offline build](build.txt) completed in a new target. Its [installation rehearsal](clean-smoke.txt) passed. After retirement, [40 Rust tests](tests.txt) and [the normal package check](install.txt) passed. Both packages opened the dashboard twice, exited cleanly and preserved the test profile through uninstall. Separate builds have distinct hashes. The normal package contains the previously validated Phase 6B executable.
- The [post-retirement recovery test](recovery.txt) ran the archived app, launched Rust on fresh and imported synthetic data, verified the saved model and voice after restart and export, and restarted Electron. The test verified independent profile hashes. All four ZIP files passed integrity checks.

## Recovery and scope

The machine-local backup is `.data/phase-6b/electron-original/electron.zip`. Use the [isolated archive recovery commands](../phase-6b/README.md#rollback) at the end of that section. The old Electron npm shortcuts are retired. For source recovery extract `.data/phase-6c/source.zip` in a separate location. It includes the pre-retirement manifests and renderer sources. The retired working directories are under `.data/phase-6c/retired`. These ignored backups are local and do not travel with a git clone.

The [pilot findings](../phase-6a/README.md) still apply, including visual differences, offline-only functionality, earlier timing failures and DX12 diagnostic allocations. This phase verified packaging and recovery on the existing Windows PC. It did not repeat the GPU endurance suite or migrate the original Electron profile.
