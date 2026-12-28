# Timing multi-device Android reviews

A developer reviewing a bundle for 16 devices wants the same split selection, size estimate and evidence on every rerun. The v0.5 change targets the time spent restarting Java for each device. The preselected target is a reduction of at least 20% in median warm time for a 16-profile comparison of `good.aab` and `broken.aab`, with the example Android policy.

## Results on Windows x64

Comparing the two sample bundles for **16 profiles** took a median of **76.20 seconds in 0.4.0 and 10.18 seconds in the 0.5.0 source build**. That is **86.6% less elapsed time** in this run. The process count dropped from 100 to 39 and the maximum job commit stayed around 650 MiB. Both builds found the same four affected ARMv7 profiles. The complete JSON report matched across versions for every case.

**Alternating check.** To reduce the influence of changing workstation load, we repeated the 16-profile comparison with alternating build order. After one warm-up per binary, the three v0.4.0 times were 34.01, 32.39 and 37.85 seconds. The three v0.5.0 times were 7.46, 7.40 and 8.77 seconds. Median time fell from **34.01 to 7.46 seconds**, a **78.1% reduction**. Every report matched the first study. Both measurements exceeded the 20% target.

![Warm AAB comparison times in seconds from 0.4 to 0.5 for 1, 4, 16 and 64 profiles. The table lists all values.](../benchmarks/performance/windows.svg)

Read each cell from **0.4.0 → 0.5.0**. Cold is the first run. Warm is the median of the repeats. Peak commit is the largest sample, and descendants are the median across all samples in that row. The small controls use milliseconds.

| Task | Profiles | Cold | Warm | Peak MiB | Descendants |
| --- | ---: | ---: | ---: | ---: | ---: |
| AAB archive (ms) | — | 81.82 → 22.55 | 68.74 → 17.54 | 2.25 → 2.23 | 1 → 1 |
| Demo APK (ms) | 1 | 91.14 → 22.75 | 81.18 → 19.40 | 2.20 → 2.18 | 1 → 1 |
| Demo APK (ms) | 4 | 50.50 → 77.96 | 88.47 → 23.00 | 2.19 → 2.18 | 1 → 1 |
| Demo APK (ms) | 16 | 227.14 → 198.95 | 59.06 → 23.31 | 2.23 → 2.23 | 1 → 1 |
| Demo APK (ms) | 64 | 582.86 → 542.17 | 254.53 → 26.97 | 2.55 → 2.55 | 1 → 1 |
| AAB delivery (s) | 1 | 15.40 → 6.09 | 10.79 → 5.91 | 645.75 → 646.12 | 40 → 40 |
| AAB delivery (s) | 4 | 28.92 → 6.58 | 31.59 → 10.01 | 651.28 → 645.28 | 52 → 39 |
| AAB delivery (s) | 16 | 75.58 → 10.72 | 76.20 → 10.18 | 648.78 → 646.01 | 100 → 39 |
| AAB delivery (s) | 64 | 385.45 → 17.41 | 353.65 → 13.56 | 648.23 → 645.39 | 292 → 39 |

**Interpretation.** These are measurements on one workstation, with v0.4.0 run first. Background work varied, including compilation and tests during the original 64-device run. Even the single-device path, which still runs individual commands, took 10.79 then 5.91 seconds warm. The cold four-profile demo APK took 27.46 ms longer in 0.5.0. Its code path does not use the new selector. These controls show why the timing difference cannot be attributed solely to the change. The drop in process count is the more direct evidence. Results for larger apps, other operating systems and different machines may vary.

The [raw samples](../benchmarks/performance/windows.json) include the input and executable hashes, timing, memory and exit for each run. Both binaries used the GNU x64 release profile on Windows 10.0.26300, an Intel Core i5-13450HX with 16 logical processors, 31.7 GiB of RAM, Node 24.22.3, JDK 17.0.21.1 and bundletool 1.18.3. The original was built from `v0.4.0` at `f1ec2b3`. See the [verification record](verification.md#version-050) for the candidate and the separate incomplete-evidence tests.

## What changed

RelDoc 0.4.0 launches `extract-apks` and `get-size total` separately for each eligible profile on each build. Reviewing two bundles with 16 eligible profiles starts 64 JVMs for those steps alone. Going from one to four profiles adds twelve launches. Both versions still check the pinned JAR, stage each bundle against its digest, build the APK set and validate its contents.

For two or more eligible profiles on a build, v0.5 starts a single [JDK 17 helper](../src/delivery/Select.java) for that APK set. Each profile has its own input JSON, newly constructed bundletool commands, extraction directory and size result. The [Rust worker](../src/delivery/worker.rs) reads and validates every selected APK. The helper exits before the next build starts. For one eligible profile the original single-device path remains in use.

- The JVM stays alive only for the current build. RelDoc stores no reusable app results, APK sets or decisions across invocations or MCP calls.
- The helper runs the official, digest-verified bundletool classes against files staged under the private temporary directory. It receives only generated directory names. No app code or build script is executed.
- RelDoc removes each device directory after reading the splits. Only one device is processed at a time. A size failure retains the verified splits. A rejected device stays unknown while the other devices can still provide evidence. If the helper crashes, completed device results remain available. Unfinished profiles on that build stay unknown. A worker crash, invalid response, timeout or cancellation prevents a passing decision.
- Use a full JDK 17 with its source launcher for the faster path. If Java does not report the `jdk.compiler` module, RelDoc chooses the individual commands before starting device selection. It never retries a failed selection to obtain a pass. See [Android setup and limits](android.md#analysis-isolation).

## Measurement protocol

The [runner](../benchmarks/performance/run.mjs) creates 1, 4, 16 and 64 distinct specs. It cycles through ARMv7 Spanish, ARM64 Arabic, ARM64 English/French and x86-64 Japanese, increasing density by 10 dpi for each group of four. It preserves the order of language and ABI preferences. Every profile remains eligible. Each ARMv7 device must report `NATIVE_MISSING` for `lib/armeabi-v7a/libvoice.so`. A confirmed failure with exit 1 is the expected decision.

1. Run AAB archive inspection with no profiles as a separate control. Run the local simulated APK comparison at all four profile counts. Neither operation calls bundletool.
2. Run the real two-bundle comparison including archive reading, staging, starting tools, building APK sets, extracting splits, estimating downloads, validation, JSON rendering and process shutdown. Do not subtract the control from this time.
3. Start a new CLI process per sample. **Cold** means the first invocation of that case and binary. **Warm** means an immediate repeat with the same input and the operating system's file caches left in place. No cache is forcibly cleared. This protocol does not measure a fresh boot.
4. Collect one cold and three warm samples for the primary case and all archive controls. Collect one cold and one warm sample for the remaining AAB delivery sizes. Only the 16-profile warm median is the performance target. A single repeat is descriptive.
5. Measure elapsed time with a monotonic stopwatch. [The Windows monitor](../benchmarks/performance/windows.ps1) assigns each new process to a Windows job immediately after launch, counts descendants using total job processes minus the CLI and reads peak job committed memory. This includes Windows helper processes and children of Java, including AAPT2. Process counts can include a console host even for the archive controls. Processes that exit before job assignment can escape counting. Peak commit differs from resident memory. Runtime installation, fixture generation, the monitor and report validation are outside the measured time.
6. Validate the result, profile coverage and projected split data, then compare SHA-256 over the entire parsed and reserialized JSON report across all samples for that case. Any change in report contents, ordering, inputs, host or tool versions invalidates the comparison. The separate [equivalence exercise](../benchmarks/performance/equivalence.mjs) tests incomplete evidence and corrections at unchanged paths.
7. For a separate check of variation over time, rerun just the 16-profile case. Alternate the order of the builds in each pair. The first pair warms both binaries. Compute the two medians from the remaining three pairs. The original target still uses the full study. Check both runs against the same report hash.

## Reproduce

Run the original CLI and the candidate on the **same machine** with the **same files**. Use Node 24 and 64-bit Windows PowerShell. The measurement adapter currently uses Windows job counters. The CLI and the saved-evidence audit are cross-platform.

1. Build `v0.4.0` in its own checkout using `cargo build --locked --release`. Copy its release executable to `target/v040-baseline.exe` in this checkout. Use the same target triple, Rust toolchain and build profile for both binaries.
2. Follow the [Android guide](android.md) to set `RELDOC_JAVA` and `RELDOC_BUNDLETOOL` and build the four sample AABs once in `target/android`. Keep the source fixtures and devices unchanged.
3. Close other heavy jobs. Use new labels for each repetition because the runner refuses to overwrite raw measurements. Run from the repository root.

```powershell
cargo build --locked --release
node benchmarks/performance/run.mjs original target/v040-baseline.exe target/android
node benchmarks/performance/run.mjs candidate target/release/reldoc.exe target/android
node benchmarks/performance/run.mjs repeat target/v040-baseline.exe target/android target/release/reldoc.exe
node benchmarks/performance/check.mjs target/performance/original target/performance/candidate target/comparison.json target/performance/repeat
node benchmarks/performance/equivalence.mjs target/v040-baseline.exe target/release/reldoc.exe target/android
```

For the saved measurements, run `node benchmarks/performance/check.mjs` and `node --test benchmarks/performance/score.test.mjs`. New runs write local plans, input copies and complete reports under the ignored `target/performance` directory. Only the paired measurements and report hashes are suitable for sharing. Keep private builds and absolute paths out of version control.

### Check the Java fallback

After the above run, create a test-only runtime with the same JDK 17. Choose a new output folder. The comparison should find the ARMv7 problem and exit 1. The parsed JSON should match the four-device result obtained with v0.4.0. Node reads the CLI output directly as UTF-8 to preserve punctuation even on Windows PowerShell.

```powershell
$bin = Split-Path -Parent $env:RELDOC_JAVA
& "$bin\jlink.exe" --add-modules java.se,jdk.unsupported,jdk.crypto.ec,jdk.zipfs,jdk.charsets,jdk.localedata,jdk.management --output target/runtime05 --no-header-files --no-man-pages
if ($LASTEXITCODE -ne 0) { throw 'Could not create Java runtime' }
if ((& .\target\runtime05\bin\java.exe --list-modules) -match '^jdk\.compiler@') { throw 'Unexpected compiler' }
@'
const assert = require('node:assert/strict')
const { spawnSync } = require('node:child_process')
const run = spawnSync('target/release/reldoc.exe', [
  'compare', 'target/android/good.aab', 'target/android/broken.aab',
  '--policy', 'examples/android/policy.json', '--format', 'json',
  '--devices', 'target/performance/candidate/devices-4',
  '--java', 'target/runtime05/bin/java.exe'
], { encoding: 'utf8' })
if (run.error) throw run.error
assert.equal(run.status, 1)
assert.deepEqual(JSON.parse(run.stdout), require('./target/performance/original/delivery-4-0.json'))
console.log('Identical four-device report')
'@ | node -
```

The [peer comparison](comparison.md) measures different tasks. No peer timing is inferred from this experiment. The [reliability evaluations](verification.md) check separate, frozen decision labels.
