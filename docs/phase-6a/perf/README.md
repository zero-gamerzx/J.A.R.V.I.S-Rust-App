# Phase 6A · DX12 memory and redraw investigation

The Windows pilot uses DX12 on one Intel UHD 630 PC. The renderer remains a side-by-side preview. The measurements below concern application callbacks and memory on that PC. Electron remains the default.

## Upload allocation

The [stage isolation run](baseline/stages.csv) separated idle animation, resizing, navigation, minimization and overlay switches. Rust live bytes stayed nearly flat in earlier tests. A [Windows heap histogram](../../../apps/desktop-rust/examples/heap_sizes.rs) identified the accumulating allocation size without collecting block contents. The live count of 87-byte blocks grew from 1,079 to 9,219 between 8.03 and 62.24 seconds of [idle DX12 animation](idle/sizes.csv), about two per frame at 75 Hz. [Vsync](sync/sizes.csv) showed the same pattern. The [blank window](blank/sizes.csv) stayed at 33.

[Controlled offscreen test](belt.txt) · [Renderer](../../../apps/desktop-rust/src/scene.rs) · [Fixed idle histogram](recycled/sizes.csv)

For each group of 300 offscreen submissions, zero, one, two and four direct queue writes increased the count by 0, 300, 600 and 1,200 respectively. The scene previously issued two direct writes per frame. It now uses a staging belt owned by the pipeline to upload the 128-byte uniform header and 263 four-float vectors together. The upload is submitted before drawing. Buffer recall occurs after submission. The first 300 recycled uploads added one block. The next 600 added zero. In the running HUD, eight successive samples held at 110. The experiment identifies the triggering API on this machine. It does not establish which component inside the graphics stack is responsible.

## Two diagnostic endurance runs

[Interactive memory chart](memory.html) · [Counts and five-minute medians](summary.txt) · [Minute detail](memory.txt) · [Before](../../phase-5/heap-dx/stability.csv) · [After](../../phase-5/heap-fixed/stability.csv)

Both diagnostic builds used a counting allocator and sampled the Windows default heap separately. Their workloads combined HUD state changes, navigation, terminal bursts, overlay switches, resizes and minimize/restore. The baseline ran 1,802.936 seconds and the upload fix ran 1,804.657 seconds. Both used isolated test directories. Some builds and diagnostics overlapped the baseline. The system drive ran out of space during an unrelated temporary fallback extraction in the baseline run. The recorded CSVs were on the project drive and passed sequence checks. Heap sampling can perturb scheduling, so these runs are excluded from timing claims.

| First → last five-minute median, MiB | Before, 346 cycles | Reusable uploads, 347 cycles |
| --- | ---: | ---: |
| Private memory | 91.00 → 111.08 | 91.81 → 93.03 |
| Allocated on Windows default heap | 13.84 → 30.97 | 12.74 → 13.20 |
| Committed on Windows default heap | 19.70 → 39.74 | 18.15 → 19.20 |
| Rust live requests | 3.56 → 3.56 | 3.58 → 3.59 |
| Shared GPU | 66.38 → 66.39 | 69.00 → 69.00 |

The increase between the private-memory medians fell from 20.08 to 1.22 MiB, about 94%. During the final 15 minutes the medians were 92.80, 92.80 and 93.03 MiB. Shared GPU usage settled about 2.6 MiB higher. The measured per-frame accumulation stopped. Small residual growth remains in the Windows heap. A 30-minute observation cannot establish an indefinite plateau or rule out other leaks.

The fixed-size [Vulkan check](idle-vk/sizes.csv) did not show the same 87-byte accumulation. A distinct [Vulkan resize trial](../../phase-5/isolation-vk/stability.csv) was stopped after nine valid samples because shared GPU memory reached 844 MiB. The last incomplete row reflects shutdown. The harness now stops stress tests if shared usage increases more than 512 MiB over the first sample. The pilot stays on DX12. This early counter result is superseded by [kernel accounting](vulkan-accounting.md) and the [latest controlled comparison](../README.md).

## Redraw diagnosis

The [earlier 88.53 ms gap](../../phase-5/pilot3-bench/dx12-wide-no_vsync-paced-delays.csv) involved delayed tick delivery. With the upload fix alone, a [revision 4 trace](../../phase-5/pilot4-repeat-1/dx12-wide-no_vsync-paced-delays.csv) had two delayed ticks with a 67.82 ms maximum redraw interval. No update or view construction exceeded 4 ms at the gap. The original event did not have enough instrumentation to assign a single cause.

For animated backgrounds on non-dashboard screens, the compositor thread now requests repaint of the current widget tree. The shader reads elapsed time on each paint. Input still updates the model immediately. The dashboard, interactive HUD, overlays and fixed captures retain their normal paths. A first attempt switching between full updates and direct paints every few frames reduced timing consistency and was discarded.

One intermediate build stalled for 5.28 seconds at a route change. The [trace](../../phase-5/pilot5-repeat-2/dx12-wide-no_vsync-paced-backdrop.csv) showed the pause until the next input. A global pending flag could outlive the old subscription. The [frame gate](../../../apps/desktop-rust/src/native.rs) now belongs to a single producer and is released when the last copy of a tick is handled or dropped. A unit test exercises cancellation, cloning and replacement. The revised shell passed [200 route changes](route-gate.log).

Revision 6 recorded a [57.61 ms gap](timing6.txt) near the terminal workload. [Fallback font timings](fonts.log) did not justify a new warmup. Terminal bursts now reuse the 128 bounded row buffers while processing all 2,048 lines per burst. Tests cover row order, buffer reuse and old text removal. The [revision 7 mixed tests](timing7.txt) peaked at 25.02 ms. The animation preflight then caught a counting error because background redraws no longer require model updates. Revision 8 counts the actual background uploads in tracing mode and resumes the dashboard clock on navigation. The preflight assertions were kept.


## Revision 8 release validation

[Installed build summary](release.txt) · [Raw samples](../../phase-5/installed8/stability.csv) · [Assertions](../../phase-5/installed8/events.txt) · [Animation counters](../../phase-5/installed8/first.log) · [Archive hashes](packages8.log)

The installed executable matched the SHA-256 stored in the package manifest. The regular DX12 build completed 348 cycles in 1,802.955 seconds. That included 1,392 resizes, 348 restores, 70 overlay round trips, 630 rapid route assertions and 70 terminal bursts. The installed app was uninstalled after the test. This run did not use heap instrumentation.

| Five-minute window | 0–5 | 5–10 | 10–15 | 15–20 | 20–25 | 25–30 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Median private MiB | 93.754 | 93.871 | 94.762 | 94.762 | 94.762 | 94.762 |
| Median shared GPU MiB | 69.16 | 69.16 | 69.16 | 69.16 | 69.16 | 69.16 |

The installed build held the same median private memory for the final 20 minutes. Handles fell from 410 to 403. This is strong evidence against recurrence of the sustained DX12 growth in the tested workload.

[Timing summary](timing8.txt) · [Animation uploads](animation8.txt) · [Run 1](../../phase-5/pilot8-repeat-1/dx12-wide-no_vsync-paced.csv) · [Run 2](../../phase-5/pilot8-repeat-2/dx12-wide-no_vsync-paced.csv) · [Run 3](../../phase-5/pilot8-repeat-3/dx12-wide-no_vsync-paced.csv)

| 60-second mixed run | Redraw callbacks | p95 ms | Worst ms | Within 14.67 ms | Over 50 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 4,512 | 13.636 | 24.063 | 99.756% | 0 |
| 2 | 4,511 | 13.555 | 25.164 | 99.823% | 0 |
| 3 | 4,515 | 13.551 | 18.276 | 99.778% | 0 |

All three 1920 × 1032 runs covered all ten routes after a three-second warmup. Mean process CPU ranged from 1.06 to 1.16% and the mean sampled process GPU 3D engine maximum ranged from 62.18 to 63.09%. All 11,334 recorded background shader uploads advanced in time. No 88.53 ms gap recurred. This verifies the mixed callback target on this machine without proving the root cause of the historical gap or physical presentation latency.

## Additional stress tests

The first [150 Chat checks](chat8.txt) peaked at 50.790 ms with 97.747% within budget. The [repeat](chat8-confirm.txt) peaked at 43.561 ms with 92.846% within budget. All [4,544 repeat uploads](chat-animation8-confirm.txt) advanced in time. The repeat missed more frame deadlines despite its lower worst gap.

The [first 200 transitions](routes8.log) peaked at 57.841 ms. A separate experiment combined lazy sample generation with a shared route flag. Its [transition peak](routes-single.log) reached 84.441 ms. Both changes were discarded. The measurements do not isolate either experiment as a cause.

The [repeat navigation test](routes8-confirm.log) failed the 50 ms limit again at 52.936 ms across 200 transitions. The [callback gap](route-confirm8/routes.csv) spans 50,815.368 to 50,868.304 ms. No [recorded slow stage](route-confirm8/routes-delays.csv) ended in that window. Attribution remains open. Keep Phase 6B paused.

### Reproduction

Run serially from apps/desktop-rust with the verified pilot-10 package in target/pilot10. Choose fresh trial names on each pass. The [heap harness](../../../apps/desktop-rust/pilot/heap.ps1) and [offscreen diagnostic](../../../apps/desktop-rust/examples/heap_sizes.rs) are separate from the [release shell checks](../../../apps/desktop-rust/shell-check.ps1).

~~~powershell
$bin = 'target/pilot10/pilot-10/JarvisPilot.exe'
./pilot/endurance.ps1 -Trial fresh-endurance
./pilot/repeat.ps1 -Trial fresh-mixed
./pilot/chat-stress.ps1 -Trial fresh-chat -Binary $bin
python ../../docs/phase-6a/perf/timing.py fresh-chat
python ../../docs/phase-6a/perf/backdrop.py fresh-chat
./pilot/routes.ps1 -Trial fresh-routes -Binary $bin
~~~

## Revision 10 · Repaint fallback and isolated fixtures

The [revision 8 trace](route-confirm8/routes-backdrop.csv) showed a break in background uploads during a redraw stall. No recorded slow stage ended during that gap. The Windows paint queue can coalesce invalidations. The revised scheduler observes a counter incremented when the background shader reaches prepare. If two successive refreshes see no progress, it also sends an ordinary UI tick through the existing single-message gate. This keeps the compositor wait off the UI thread and avoids an unbounded queue. The traces do not prove a single cause for all historical stalls.

| DX12 at 75 Hz | Navigation worst ms | Chat worst ms | Chat within 14.67 ms |
| --- | ---: | ---: | ---: |
| Revision 8 repeat | 52.936 | 43.561 | 92.846% |
| First fallback test | [38.008](watch-route1.log) | — | — |
| After fixed pose initialization | [40.451](watch-route2.log) | [39.022](chat-watch2.txt) | 95.378% |
| Packaged revision 10 | [35.099](route10.log) | [22.134](chat10.txt) | 98.501% |

Every navigation run checks 200 transitions. The [packaged Chat trace](chat10-animation.txt) contains 4,604 advancing shader times across 150 checks. The route harness now rejects truncated and non-monotonic traces.

### Visual evidence

The old Text-to-Speech captures sometimes omitted two lines of text. Frozen fixtures now set the HUD pose once and schedule readback after the view settles, without animation updates rebuilding the editor during capture. The first attempt exposed [three dashboard pose changes](watch1.txt). After initializing the pose, [repeat one](watch2.txt) and [repeat two](watch3.txt) both matched all 87 revision 3 images. The visual checker returns failure on differences, missing fixtures or changed dimensions. It rejected the known bad revision 8 capture and accepted the matching revision 3 control.

The [reference harness](overlay.cjs) uses a disposable Electron profile, blocks HTTP and HTTPS, sets the client to 368 × 64 and sends the existing overlay-mode event with true. It checks for both camera and screen controls. This is a forced renderer reference. The original main process only sends false.

| Electron renderer | Previous native | Revision 10 |
| --- | --- | --- |
| ![Electron](electron-overlay.png) | ![Previous](../../phase-5/pilot3-visual/fixture-0-overlay.png) | ![Updated](../../phase-5/final10/fixture-0-overlay.png) |

The native overlay now aligns the status ring, power control, icons, separator and expand target with the reference. The 32-pixel expand control stays clickable across its full width. The right drag region starts after the button. No camera, microphone, power or sharing capability was enabled.

[All 84 non-overlay images matched](screens10.txt). The three intentional overlay changes still fail strict comparison to revision 3. [RGB mean absolute error](overlay10.txt) on Electron’s measured #050505 background fell from 7.759 to 3.445 out of 255. On white it rose from 31.223 to 33.439. Electron captures an opaque RGB rectangle. Native corners remain transparent, so an exact cross-background match is unavailable from this reference. Keep the overlay under visual review.

### Later control

A [fresh revision 8 control](control8-now.txt) reached 97.921% within budget, with five gaps above 50 ms and a 448.858 ms maximum. This was a separate run on the older executable. It shows the earlier build also varied across sessions. The measurement does not establish why. Revision 10 peaked at 36.225 ms over [three mixed runs](timing10.txt) and 30.645 ms over [three repeats](confirm10.txt). Only one run reached 99%. Physical presentation remains unverified.
