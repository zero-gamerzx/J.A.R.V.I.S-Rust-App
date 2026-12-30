# Phase 6A · Windows side-by-side pilot

**Revision 3 · Automated local pilot.** Electron stays the default. No launch associations, live profiles or original Electron files were changed. The pilot packages are unsigned and require PowerShell 7.4 or later. No human acceptance or cutover approval is implied.

[Package hashes](packages.log) · [Lifecycle](lifecycle.log) · [Resize test](bounds3.log) · [Offline startup](offline3.log) · [Profile rehearsal](populated.log) · [Release tests](tests3.log) · [Clippy](clippy3.log)

## Window restoration

The [original failure](stale.log) was reproducible by delivering an outdated WM_SIZE after the real client area had settled. The live window measured 900 × 670 while the saved size became 1440 × 753. This reproduces a failure mechanism, although the notification sequence in the first pilot was not recorded. The Windows shell now checks current client dimensions converted to logical units when handling resize and when the asynchronous maximized query returns. Minimized and maximized windows are excluded from this correction.

[Eight launches](bounds3.log) included a delayed 1440 × 753 notification on every launch and a real resize to 1050 × 720 on the third. Every saved size matched the live window and persisted across restarts. The [final ZIP](bounds-final.log) passed five more launches and a [fresh offline run](offline-final.log). The upgrade test deliberately retains any existing dimensions, including a 1440 × 753 profile created by revision 1. The installer cannot tell whether an existing size was intentional. Resize once and close normally to replace an unwanted old size.

## Installation and recovery

The [installer](../../apps/desktop-rust/pilot/setup.ps1) verifies the executable checksum, refuses downgrades, and keeps data outside the program directory. A relative-path bug found during testing was fixed and the final installed binary was exercised from a relative destination. The [lifecycle test](../../apps/desktop-rust/pilot/check.ps1) rejected a corrupt manifest, installed revision 1, upgraded to 3, restarted and removed it. The profile hash remained unchanged. The [Electron recovery installer](../../apps/desktop-rust/pilot/electron-setup.ps1) extracted a checksum-verified fallback to an empty directory. Its isolated launcher opened JARVIS Desktop and saved window state under its own data directory.

The [offline harness](../../apps/desktop-rust/pilot/offline.ps1) created a temporary Windows AppContainer with no capabilities, initialized a fresh profile and opened the installed dashboard on Intel UHD Graphics 630 using DX12. It removed the container and uninstalled the pilot. This tests process-level isolation. The PC remained online.

The installed executable also passed the [populated rehearsal](populated.log), including malformed imports, overwrite refusal and restart. Electron opened the [original Code profile](../phase-5/pilot3/rollback.log) and the [exported Cowork profile](../phase-5/pilot3/exported.log). The synthetic input hash remained unchanged. No real user data was needed.

## Separate visual and GPU checks

[Analysis](verify.py) · [Results](results.txt) · [Timing](bench.log) · [Repeat 1](pilot3-repeat-1.log) · [Repeat 2](pilot3-repeat-2.log)

The installed pilot captured 29 views in three themes at 1280 × 800. Of the 87 pairs against archived Rust captures, three differed in small areas of Performance, Text-to-Speech and Translator. All 87 matched both a fresh revision 1 control and a repeat revision 3 capture pixel-for-pixel. No new rendering regression was detected in that matrix. This compares Rust builds only. The original Electron comparison remains separate.

Four 60-second mixed workloads exercised all ten routes at 1920 × 1032 on Intel UHD 630. The first DX12 run had a single 88.53 ms callback gap around 52 seconds with a [75.28 ms tick delivery delay](../phase-5/pilot3-bench/dx12-wide-no_vsync-paced-delays.csv). Its cause is unconfirmed. Two isolated DX12 repeats peaked at 40.37 and 20.98 ms. Vulkan peaked at 25.08 ms. Between 99.667% and 99.845% of callback intervals met 14.67 ms. No repeatable gap over 50 ms appeared. These are redraw callbacks, not physical presentation times. The pilot was uninstalled after testing.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot-final. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](packages.log) before extraction. Extract pilot-3.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot-final/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-3
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-3
~~~

Phase 6B remains paused. Earlier [Phase 5 findings](../phase-5/README.md) about long-run private memory, Electron parity, hardware coverage and physical presentation remain open.

