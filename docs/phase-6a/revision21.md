# Phase 6A · Revision 21 single-monitor recheck

**Keep Electron as default.** The active-display reruns passed timing checks. A prior long presentation, residual image differences and private memory drift remain under review. [Revision 20](revision20.md) contains the earlier latency and recovery baseline.

## Reproduction and fix

After extended inactivity [the diagnostic](perf/presentation39.txt) returned no frames and an independent DwmFlush probe averaged 257.9 ms. A keep-awake request alone left it at 260.7 ms. Waking the display restored 13.3 ms. The Windows AC display timeout was 15 minutes. The [measurement wrapper](../../apps/desktop-rust/pilot/active-display.py) now requests an active display during testing, wakes it if the preflight is slow, checks again after the run and restores the thread request. Power settings are unchanged.

[Background collection](perf/presentation40.txt) missed many presentation IDs even with regular callbacks. The [foreground runner](../../apps/desktop-rust/pilot/presentation.ps1) addresses this sampling issue. The [audit](perf/audit.py) fails incomplete sweeps, budget misses, long gaps and ambiguous long intervals with missing samples. These changes affect measurement only.

* [Initial release](perf/audit39.log) included a late start with nine routes and a separate 81.55 ms gap. [Active release](perf/timing40.txt) cleared 99.66% in all three trials with a maximum callback gap of 25.465 ms.
* [First foreground set](perf/presentation41.txt) exceeded 99.5% but one consecutive-ID interval lasted four refreshes (53.35 ms). Its cause remains unresolved. [Repeat](perf/stats43-presentation.txt) passed 3/3 at 99.489%, 99.466% and 99.533% with no interval above three refreshes. No slow samples were removed.
* [First endurance](perf/release39.txt) completed 347 cycles. [Active endurance](perf/release42.txt) completed 348 cycles over 1,800.852 seconds with 1,392 resizes and 70 overlay cycles. [Display waits](perf/display42.log) stayed near 13.3 ms at both endpoints. GPU shared medians settled at 71.316 MiB after the first window and handles held at 396. Private medians were 90.562, 98.773, 98.930, 99.195, 99.195 and 99.387 MiB. A 0.614 MiB rise after the second window does not establish a leak or a plateau.

Run from apps/desktop-rust using fresh trial names.

~~~powershell
$build = @(./pilot/build-stats.ps1)
$diagnosticRelativePath = Resolve-Path -Relative ($build[-1] -replace '^Diagnostic executable ', '')
python pilot/active-display.py pwsh -NoProfile -File pilot/presentation.ps1 -Binary $diagnosticRelativePath -Trial fresh-stats
python pilot/active-display.py pwsh -NoProfile -File pilot/repeat.ps1 -Trial fresh-release
python ../../docs/phase-6a/perf/audit.py fresh-release-1 fresh-release-2 fresh-release-3
python pilot/active-display.py pwsh -NoProfile -File pilot/endurance.ps1 -Trial fresh-installed
python ../../docs/phase-6a/perf/release.py 21 --trial fresh-installed --repeat fresh-release
~~~

## Visual and behavioral evidence

[Revision 21 review](perf/review37.log) covers 522 captures. [General settings](perf/visual37.md) improved from 8.087 to 7.975 mean channel error and the 29-screen average fell from 5.771 to 5.767. [Four screens across 72 combinations](perf/scaled37.html) averaged 9.583 versus 11.717 in revision 17. These are existing revision 21 captures. Native text rendering, dynamic content and offline states still differ. [Release tests](perf/all37.log) passed 39/39. [Rust Anything local gates](perf/behavior37/gates.log) passed across nine helper sets after the shared cache attempt failed. See [lifecycle](perf/lifecycle38.log), [offline](perf/offline37.log) and [recovery](perf/recovery38.log) for package checks.

## Use and rollback

Use the files in apps/desktop-rust/target/pilot21. Compare Get-FileHash output for each ZIP against [the recorded SHA-256 values](perf/packages37.log) before extraction. Extract pilot-21.zip into a new folder and keep it for launching and removal. From that folder run the following commands in PowerShell 7.4 or later.

~~~powershell
./setup.ps1 Install
./setup.ps1 Run
# Close the pilot before removal
./setup.ps1 Uninstall
~~~

The default location is %LOCALAPPDATA%/JarvisNativePilot. Back up data/profile.json to a new location before any upgrade. On an issue, close the app, preserve edits using the [export procedure](../phase-5/RECOVERY.md), uninstall and use the unchanged original Electron launcher. Uninstall preserves the native data directory. Never replace the Electron profile with native JSON.

To install the separate recovery copy from apps/desktop-rust, use the following command and run the generated run.ps1. It uses a private data directory.

~~~powershell
./pilot/electron-setup.ps1 -Archive ./target/pilot21/electron.zip -Sha256 63B2F347D684737056149F71180E0600083447688C31FBED4872909032FC6A7C
& "$env:LOCALAPPDATA/JarvisElectronFallback/run.ps1"
~~~

To reproduce from apps/desktop-rust, package.ps1 needs the archived revision 1 build under target/phase5/release, the current locked release under target/release, Electron runtime and built dist. Choose a new output folder. Run offline.ps1 in a separate PowerShell process to confine its temporary environment changes.

~~~powershell
./pilot/package.ps1 -Output target/recheck
./pilot/check.ps1 -Packages target/recheck
./pilot/bounds.ps1 -Stale -Package target/recheck/pilot-21
pwsh -NoProfile -File ./pilot/offline.ps1 -Package target/recheck/pilot-21
~~~




