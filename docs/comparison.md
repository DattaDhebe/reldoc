# RelDoc, bundletool, Diffuse and APKEditor

**Which tool should I use before shipping?** Use [bundletool](https://developer.android.com/tools/bundletool) to generate and select APKs and estimate downloads. Use [Diffuse](https://github.com/JakeWharton/diffuse) for a broad archive diff. Use [APKEditor](https://github.com/REAndroid/APKEditor) to inspect package contents. Use RelDoc when your decision depends on which devices lost support, which libraries are required, how much download growth you allow and whether a rebuild fixes the problem.

One example shows why these checks work well together. The candidate AAB was 902 bytes smaller than the original. Diffuse identified the removed ARMv7 library. The direct bundletool measurement showed the ARMv7 download shrinking by 446 bytes. APKEditor confirmed the missing file in that selected set. RelDoc applied the rule for `libvoice.so`, reported the affected device profile and marked the finding resolved after the rebuild. [Try the Android walkthrough](android.md) or [run the offline demo](../README.md#five-minute-offline-demo).

## Matched observations

Two runs on 2026-12-27 used the same eight files by SHA-256 and produced the same observations. The counts below describe distinct checks. We count each shared observation once, even when it was repeated. The three tasks overlap, so combining them into one accuracy score would be misleading.

| Direct tool | What had to match RelDoc | Result |
| --- | --- | ---: |
| [Google bundletool 1.18.3](https://github.com/google/bundletool/releases/tag/1.18.3) | Names of the selected splits, minimum and maximum download estimates in bytes, and the presence of `libvoice.so` for each of four AABs on four profiles | **16/16** |
| [Diffuse 0.3.0](https://github.com/JakeWharton/diffuse/releases/tag/0.3.0) | Exact sets of removed native paths compared with missing required paths in seven archive-only comparisons, including clean controls | **7/7** |
| [APKEditor 1.4.9](https://github.com/REAndroid/APKEditor/releases/tag/V1.4.9) | Presence or absence of `libvoice.so` in 16 selected sets plus `libapp.so` and `libflutter.so` in each of four Flutter APKs | **24/24** |

RelDoc uses bundletool internally. The [separate Java reference](../benchmarks/Reference.java) calls bundletool directly and reads selected APK entries with Java ZIP APIs. Agreement checks the integration. APKEditor inspects those same selected files, so the listing is independent of RelDoc but the choice of splits comes from bundletool.

In these single-module fixtures, the removed native paths were required and present in the baseline. A general archive removal need not block release. A pre-existing required gap can also block release without appearing in a diff. Only RelDoc was evaluated against the [1,555 release decisions](benchmark.md). No policy scores were assigned to other tools.

### What changed on each device?

| Profile | Good | Broken | Fixed | Growth | Required library in broken build |
| --- | ---: | ---: | ---: | ---: | --- |
| ARM64, Arabic | 5,729 B | 5,736 B | 5,732 B | 72,125 B | Present |
| ARM64, English and French | 5,729 B | 5,736 B | 5,732 B | 72,125 B | Present |
| ARMv7, Spanish | 9,253 B | 8,807 B | 9,252 B | 9,253 B | **Missing** |
| x86-64, Japanese | 5,679 B | 5,690 B | 5,684 B | 5,679 B | Present |

The values are upper bounds from bundletool. The rebuilt fix restored the missing ARMv7 path. A separate 66,395-byte budget blocked the two ARM64 profiles on the growth build. See [the policy](policy.md) for exit codes and how unknown delivery is handled.

## How long did the archive checks take?

![Median archive-only time by tool and input pair. See the table below for exact figures.](../assets/tool-comparison.svg)

| Workflow | Tool | First run median | Second run median | Pooled median | Min to max |
| --- | --- | ---: | ---: | ---: | ---: |
| Android AAB | RelDoc | 23.2 ms | 25.0 ms | **23.6 ms** | 19.4–34.9 ms |
| Android AAB | Diffuse | 682.2 ms | 744.8 ms | **717.3 ms** | 611.1–996.4 ms |
| Flutter APK | RelDoc | 336.3 ms | 243.0 ms | **275.3 ms** | 228.6–583.3 ms |
| Flutter APK | Diffuse | 2,725.8 ms | 2,526.7 ms | **2,635.8 ms** | 1,948.8–3,328.8 ms |

Both commands identified the same missing path on every timed trial. RelDoc ran its native CLI with the sample policy or Flutter preset and wrote JSON. Diffuse launched a new JVM and wrote its broader diff. The measurements include process startup, reading and analyzing the archive and capturing output. These two workflows differ in scope. JVM startup can dominate a small input. The numbers describe these commands on one machine and do not predict device-selection speed, long-running MCP performance or timings on a different app.

- **Host** — Windows x64 10.0.26300, Intel Core i5-13450HX, Node.js 24.22.3, OpenJDK 17.0.21.1 and the RelDoc 0.1.0 release build.
- **Inputs** — The original sample AAB and the variant missing `lib/armeabi-v7a/libvoice.so`. The other pair uses the 17,491,108-byte LocalSend ARM64 release and a disposable copy missing `libapp.so`. The copy stores entries uncompressed and grew to 24,957,524 bytes. It has an invalid signature and is only for static inspection.
- **Method** — Each run performed two warm-up pairs per input and then 12 measured pairs, alternating which tool started first. Each command ran in a fresh process with warm file caches. The harness used Node's monotonic clock and validated the missing path after timing. Setup, checksum verification, output parsing and device delivery were excluded. The pooled median averages the middle two of all 24 samples per command. No performance threshold gates CI.

## Reproduce the comparison

Read the raw records for [run 1](../benchmarks/peers/v1/run-1.json), [run 2](../benchmarks/peers/v1/run-2.json) and the [seven separate archive-only checks](../benchmarks/peers/v1/archives.json). The archive checks ran on the retained inputs after verifying identical file hashes for both runs. Each run records input and CLI hashes, tool versions, selected splits, library lists and all measured times. No APK or external executable is included in the repository.

With Node.js 24, the following commands audit the saved results and charts offline.

```sh
node benchmarks/check.mjs
node --test benchmarks/peers/validate.test.mjs
node benchmarks/peers/charts.mjs
```

The [RelDoc workflow](../.github/workflows/ci.yml) runs these offline checks on each push. Maintainers can also select **Run workflow** in GitHub Actions to repeat the comparison on Linux. Look for **Repeat the tool comparison on a manual run** in the Android job log. Linux timings will depend on the runner.

For fresh measurements, use the [Android and LocalSend setup](verification.md#additional-inputs-used-by-ci), including all three Rust Android targets, the pinned bundletool JAR, a full JDK 17 with `jar` and the public sample signing fixture. Set `RELDOC_JAVA`, `RELDOC_BUNDLETOOL` and `RELDOC_FLUTTER_APK` to absolute paths. Download these two upstream artifacts and set each variable to its absolute file path. The adapters verify the SHA-256 values before use.

| Variable | Download | SHA-256 |
| --- | --- | --- |
| `RELDOC_DIFFUSE_ZIP` | [Diffuse distribution ZIP](https://github.com/JakeWharton/diffuse/releases/download/0.3.0/diffuse-0.3.0.zip) | `e297903f8db124e3edb9afe5a92564475b166a7a0acd41ee9e0de745fd772eb3` |
| `RELDOC_APKEDITOR` | [APKEditor JAR](https://github.com/REAndroid/APKEditor/releases/download/V1.4.9/APKEditor-1.4.9.jar) | `a9cd40df818845456be6d696de6110c89edf4b0a0580cb83438ed6b25a366e67` |

```sh
cargo build --locked --release
node benchmarks/peers/run.mjs
```

The [runner](../benchmarks/peers/run.mjs) rebuilds the Android example, generates the LocalSend copies, checks device delivery and runs all three peers locally. It writes `measurements.json` and `archives.json` under `target/peer-benchmark`. Save those results before repeating the command. Runs leave the published records untouched. To inspect the precise commands, see the [comparison harness](../benchmarks/peers/compare.mjs), [Diffuse adapter](../benchmarks/peers/diffuse.mjs) and [APKEditor adapter](../benchmarks/peers/apkeditor.mjs). The timed commands correspond to the following invocations with paths relative to the generated inputs.

```sh
reldoc compare good.aab broken.aab --policy examples/android/policy.json --format json
diffuse diff --aab good.aab broken.aab
reldoc compare localsend.apk app.apk --flutter --format json
diffuse diff --apk localsend.apk app.apk
```

RelDoc returns 1 on both deliberate policy failures. The runner invokes the Diffuse Java entry point directly with a 768 MiB heap limit and captures the command output. It never installs or launches the inspected apps.
