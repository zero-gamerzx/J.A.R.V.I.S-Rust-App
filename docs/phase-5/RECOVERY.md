# Phase 5 profile recovery

This rehearsal uses synthetic data. The default application remains Electron. No live browser profile, model endpoint, project folder, microphone or ADB device is needed. Keep real snapshots private and outside version control. The files are plaintext and may contain personal settings or opaque future fields.

## Format and safeguards

[Example copy](rehearsal/record.json) · [Imported profile after edits](rehearsal/native.json) · [Export](rehearsal/export.json) · [Code](../../apps/desktop-rust/src/recovery.rs)

Use a **copy** of the five localStorage values and window-state.json from an offline test profile. The version 1 interchange file is a JSON object with numeric version 1, a storage object containing the original strings, and optional windowState and native fields. The storage allowlist includes jarvis-settings-storage and jarvis-workspace-storage as JSON strings with Zustand version 0 and a state object, plus jarvis_user_name, jarvis_adb_ip and jarvis_adb_port as plain strings. Missing stores default to fresh values. Unknown inner state fields survive a round trip. Unknown outer keys, unsupported versions, invalid known types or ranges, and files over 4 MiB are rejected. The importer accepts a serialized snapshot. It does not read Chromium LevelDB directly.

The separate Rust file has profile_version 1 and an embedded copy. With --profile the normal preview preferences and bounds files are bypassed. The regular preview without this switch continues to use its own storage. A second identical import leaves an unchanged profile alone. Conflicting imports and existing export destinations fail. Saves on clean exit use a sibling staging file, synchronization, an original-byte comparison and a rename. New destinations use a no-replace hard link. Use a local filesystem supporting hard links, such as NTFS. Keep the original and the previous export until verification is complete. A stale staging file blocks a save. Preserve both files for inspection if this happens.

Rust applies supported theme fields, visibility flags, voice, temperature, token limit, UI sounds preference, user designation, compute mode, model and reasoning labels, workspace mode, panel visibility, phone fields and window bounds. Model and phone settings do not activate a service. The project path is carried through without opening it. Unimplemented settings, including auto-start, are retained as data. Theme effects and hidden core tabs are subject to the existing native UI restrictions. Scratchpads, sample chat history, notes, test keys and terminal text are session-only.

## Export before rollback

Run in PowerShell from apps/desktop-rust using new, private filenames. Replace the example input with a copy in the format above. Close the profile window before exporting. A CLI import or export exits without opening the application.

~~~powershell
$exe = (Resolve-Path 'target/release/jarvis-probe.exe').Path
& $exe --import-copy 'E:\Private\electron-copy.json' --profile 'E:\Private\rust-preview.json'
if ($LASTEXITCODE) { throw 'Import failed' }
& $exe --shell --profile 'E:\Private\rust-preview.json'
if ($LASTEXITCODE) { throw 'Check profile save before continuing' }
& $exe --profile 'E:\Private\rust-preview.json' --export-copy 'E:\Private\before-rollback.json'
if ($LASTEXITCODE) { throw 'Keep the native profile and investigate the export error' }
~~~

For a clean rollback, close Rust and launch the original Electron app normally. Its stored state has not been replaced. Keep the export for reimport into a **new** Rust profile. To carry selected changes back to Electron, compare the exported storage values with the pre-import copy and apply the intended changes in Electron settings. The export is not an Electron installer or a live-profile restore utility. Native-only preferences have no automatic Electron equivalent. The test harness accepts synthetic profiles only.

## Rehearsal evidence

[CLI and restart assertions](recovery.log) · [Electron baseline](rehearsal/record.png) · [Rollback](rehearsal/rollback.png) · [Isolated export replay](rehearsal/exported.png)

The Electron harness ran the original main process and built renderer in temporary userData and sessionData directories. It blocked HTTP and HTTPS. The fixture included a Unicode project path and designation, a 1.35 temperature, a hidden Gallery tab and unknown state. The five seeded keys, theme color, hidden tab, client size and Code mode were checked in Electron. Rust then imported the copy, verified repeated import, rejected malformed data and unsupported store versions, and exported the unchanged state. Two native launches checked the 1280 × 800 client, skipped Gallery, opened Files, changed Code to Cowork and switched Midnight Frost to JARVIS Matrix. The second launch restored these changes. The script verified every field, rejected a conflicting reimport and refused to overwrite the export. Electron still opened the baseline in Code mode. A second isolated Electron profile loaded the edited export in Cowork mode. No real user profile was tested.

The original input SHA-256 stayed 256796E98A9BC97B0881B2E389B7DF008E4BF200899FA4A1725C0FE82B6A0ECE. [Original fixture](rehearsal/record.json) · [Rollback check](rehearsal/rollback.log) · [Export replay](rehearsal/exported.log).

Rust Anything verified the extracted Electron window dimension rules. The [initial gate](behavior/initial-gate.txt) exposed the NaN behavior of floating-point max. The port now propagates NaN in this helper and validates finite sizes at the profile boundary. [Record](behavior/record.txt) · [Diff](behavior/diff.txt) · [Gate](behavior/gate.txt). Six original cases, 36 fresh cases and six perturbations matched. Doctor flagged missing assistant integrations. The CLI ran directly. This comparison covers the rounding helpers only.

## Default release confirmation

The [release build](default-build.log) passed the [native rehearsal](confirm7.log). Two initial attempts and a diagnostic run timed out during Electron navigation. A startup delay alone failed. Disabling background throttling for the synthetic Electron window allowed the full run to pass. This harness setting applies only to recovery checks. [Record](confirm7/record.log) and [rollback](confirm7/rollback.log) verified Code mode. [Export replay](confirm7/exported.log) verified Cowork mode. Both checked all five keys, window size, theme and hidden tabs.
