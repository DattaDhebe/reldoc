<img src="./assets/reldoc.svg" width="100%" alt="RelDoc — Release checks for Android and Flutter. Compare APKs or app bundles and check what reaches each device.">

**Catch Android and Flutter packaging regressions before you ship.** RelDoc compares a known-good release with a candidate, shows which devices are affected and verifies the fix in a third build.

**Release checks in three languages** · [English](#set-up-a-release-check) · [Español](docs/es.md) · [العربية](docs/ar.md)

Review a release in your language and share the same device evidence with your team. The [Spanish](docs/reviews/es.md) and [Arabic](docs/reviews/ar.md) translations await fluent human review. [Check language coverage](docs/v0.4.md) · [Screen-reader testing](docs/screen-reader.md)

**[RelDoc 0.5.0](https://github.com/DattaDhebe/reldoc/releases/tag/v0.5.0) checks multiple Android devices faster.** On one Windows PC, a 16-profile comparison took **7.46 seconds** with v0.5.0 and **34.01 seconds** with v0.4.0. Both found the same four affected profiles. [How we measured it](#how-much-time-does-a-multi-device-check-take) · [What changed](https://dattadhebe.github.io/reldoc/releases/0.5.0/) · [Release notes](docs/releases/0.5.0.md)

**Try the RelDoc challenge** · [English](https://dattadhebe.github.io/reldoc/challenge/) · [Español](https://dattadhebe.github.io/reldoc/challenge/?lang=es) · [العربية](https://dattadhebe.github.io/reldoc/challenge/?lang=ar)

Find the affected device, verify the fix and set the smallest passing download limit. Finish all three steps to save a PNG or copy your result and a link to the challenge. Both leave the answers out.

[**Try the live demo →**](https://dattadhebe.github.io/reldoc/) Explore a missing library, verify the fix and change the download limit in your browser. No installation or uploads.

[Download RelDoc](#download-a-native-build) · [Build from source](#install-from-source) · [Run the offline demo](#five-minute-offline-demo) · [Benchmarks](#benchmarks) · [Connect an agent](#connect-an-agent) · [Use in CI](#use-in-ci) · [Español](docs/es.md) · [♡ Sponsor RelDoc](https://github.com/sponsors/DattaDhebe) · [Brave Rewards](https://github.com/DattaDhebe#brave-rewards)

## Why use RelDoc?

> **A smaller download can hide a broken release.** In the [sample review](#which-device-lost-a-library), the ARMv7 download shrank by 446 bytes because a required library disappeared. RelDoc identified the affected profile, named the missing file and confirmed its return in the rebuild.

| Before you ship | What RelDoc tells you |
| --- | --- |
| **Protect devices you support** | See which profiles lost SDK or CPU support and which selected APKs lack a required library. Use [`--flutter`](#check-real-releases) to check both the engine and compiled Dart code. |
| **Review up to 64 profiles together** | Pass one device directory to the [CLI](#compare-android-bundles) or [MCP](docs/mcp.md#multi-device-bundle-reviews). RelDoc starts one Java selector per build with a full JDK 17 and evaluates each eligible device separately. |
| **Keep downloads within budget** | Apply a [growth limit](docs/policy.md) to each device profile and see which files grew. [Gradle evidence](docs/ownership.md) can tie a changed file to the dependency that shipped it. |
| **Block a release in CI** | [Exit codes](#use-in-ci) distinguish a confirmed blocker from an incomplete check. CI can stop on either outcome. |
| **Verify the rebuild** | Run `reldoc verify` against the same baseline. See what was fixed, what persists and which new blockers appeared. |
| **Keep builds local** | The CLI reads local files without uploading your app. Share a Markdown report or use the same checks through [eight MCP tools](#connect-an-agent). |

**Try it on your machine.** After installation the [five-minute demo](#five-minute-offline-demo) reproduces the ARMv7 failure and verifies its fix without an Android SDK, Java or a phone.

**Make device support a release requirement.** List the devices your team promises to support in [`required_profiles`](docs/policy.md#require-device-support). A missing profile makes the check incomplete. Confirmed failures remain visible.

## What a review tells you

### Which device lost a library?

In the [Android example](docs/android.md), the estimated ARMv7 download shrank by **446 bytes**. The new bundle still contains `libvoice.so`, but the APKs selected for that device no longer include it.

<img src="./assets/device-review.svg" width="100%" alt="All four profiles receive libvoice.so in good.aab. Only ARMv7 Spanish loses it in broken.aab, so compare exits 1. The library returns in fixed.aab and verify exits 0.">

`reldoc compare` flags **`NATIVE_MISSING`** for [`armv7-es`](examples/devices/armv7-es.json). After the developer restores the library and rebuilds, `reldoc verify` marks the finding **resolved**.

<details>
<summary>Inspect the selected APKs and the result for each profile</summary>

| Synthetic profile | Baseline | Candidate | Rebuilt fix |
| --- | --- | --- | --- |
| ARM64, Arabic | Present | Present | Present |
| ARM64, English and French | Present | Present | Present |
| ARMv7, Spanish | Present | **Missing** | Present |
| x86-64, Japanese | Present | Present | Present |

RelDoc checks `base-master.apk` and `base-armeabi_v7a.apk` for `lib/armeabi-v7a/libvoice.so`. The estimated download falls from 9,253 to 8,807 bytes. These four synthetic profiles demonstrate delivery behavior and do not measure market coverage.

[Build the example](examples/android) · [Read the policy](examples/android/policy.json) · [Inspect the verification log](docs/evidence/windows-2026-12-27.txt)

</details>

Verification covers packaging. On a real app, test startup, native loading and playback on a device.

### Which downloads grew?

In a separate test, `growth.aab` adds a data table to the ARM64 build. Each ARM64 profile gains **66,396 bytes**. The other two downloads stay the same size.

<img src="./assets/download-size.svg" width="100%" alt="Estimated downloads for the two ARM64 profiles grow from 5,729 to 72,125 bytes. ARMv7 stays at 9,253 bytes and x86-64 stays at 5,679 bytes.">

A [download growth limit](docs/policy.md) of 66,396 bytes passes. Lower it by one byte and the check fails. [See the measurements](docs/evidence/windows-2026-12-27.txt) or [reproduce both tests](docs/android.md#read-the-evidence).

## Benchmarks

### How much time does a multi-device check take?

Comparing the same two sample Android bundles for **16 device profiles** took **34.01 seconds with v0.4.0 and 7.46 seconds with v0.5.0**. These are median times from three warm runs per version, alternating Windows GNU source builds on the same machine. The newer version saved about 27 seconds per comparison on this sample. Both versions returned identical JSON, including every missing library.

The chart shows the full study, run one version at a time. Background load varied. The 16-device medians fell by 86.6% in that study and 78.1% in the alternating check. [See the raw measurements, controls, limitations and reproduction steps](docs/performance.md).

<img src="./benchmarks/performance/windows.svg" width="100%" alt="Warm Android bundle comparisons on one Windows computer. The 16-profile median fell from 76.20 to 10.18 seconds. Counts of 1, 4 and 64 each had one warm repeat.">

### What happened across seven Android and Flutter projects?

RelDoc caught two support changes in public releases. **NewPipe raised its minimum Android API from 21 to 23. Neo Store raised it from 24 to 26.** A check against the original baseline showed that both changes persisted in the third release. Teams supporting those devices can use this evidence to decide whether to adjust the build or change their support policy.

The [v0.3 APK benchmark](docs/benchmark-v2.md) covers **21 upstream releases, 14 release pairs and five profiles**. RelDoc matched the expected verdict, blocking findings and verification states in 123 of 123 cases. All 72 repeated comparisons agreed. [See results by project, evaluation group and case type](benchmarks/v2/report.md).

<img src="./assets/benchmark-v2.svg" width="100%" alt="RelDoc matched 105 passes, 17 blocks and one incomplete outcome. Of 123 cases, 107 used unchanged upstream releases, eight used modified copies and eight used generated fixtures.">

**Limits of this sample.** A separate AI reviewer derived the labels before the first run. The two held-out projects contributed 35 cases and had no new support loss in their original releases. All missing mandatory paths came from modified or generated files. The sample reuses builds and does not measure runtime behavior, store delivery or accuracy across all apps.

### Original release benchmark

The [release benchmark](docs/benchmark.md) measured **100% precision and recall on 1,406 decidable cases**. RelDoc detected every required path in all 798 missing-library cases. All 149 incomplete or invalid inputs returned exit 2. Most cases are synthetic. Real-build coverage comes from one Android sample and one public Flutter release.

<img src="./assets/benchmark.svg" width="100%" alt="Of 1,555 cases, 805 blocked, 601 passed and 149 returned incomplete or invalid. All expected outcomes matched.">

### How do the results compare with other tools?

We ran the tools on the same files. The table counts matching observations for each shared task. RelDoc adds device-specific policies, CI decisions and rebuild verification to those observations.

| Tool | What we compared | Matched |
| --- | --- | ---: |
| [Google bundletool](https://github.com/google/bundletool) | Selected splits, download ranges and library presence across four builds and four profiles | **16/16** |
| [Diffuse](https://github.com/JakeWharton/diffuse) | Removed native library paths across three AAB pairs and four APK pairs | **7/7** |
| [APKEditor](https://github.com/REAndroid/APKEditor) | Library presence in selected APK sets and Flutter packages | **24/24** |

RelDoc uses bundletool for AAB device selection, so that row checks the integration. The other tools were evaluated only on the tasks above.

<img src="./assets/tool-comparison.svg" width="100%" alt="Median archive-only times over 24 runs per command on Windows. AAB, RelDoc 23.6 ms and Diffuse 717.3 ms. APK, RelDoc 275.3 ms and Diffuse 2,635.8 ms.">

These timings cover two specific archive comparisons on one Windows machine. Each command starts a new process. RelDoc runs a native policy check. Diffuse starts a JVM and produces a broader diff. **Device selection and download estimates are outside these timings.** [See commands, raw samples and limitations](docs/comparison.md).

## Download a native build

Choose a **v0.5.0** ZIP for your system. Compare its digest with the exact filename in [SHA256SUMS](https://github.com/DattaDhebe/reldoc/releases/download/v0.5.0/SHA256SUMS) before extracting it.

| Download | Verify in the download directory |
| --- | --- |
| [Windows x64](https://github.com/DattaDhebe/reldoc/releases/download/v0.5.0/reldoc-0.5.0-x86_64-pc-windows-msvc.zip) | `Get-FileHash -Algorithm SHA256 .\reldoc-0.5.0-x86_64-pc-windows-msvc.zip` |
| [Linux x64](https://github.com/DattaDhebe/reldoc/releases/download/v0.5.0/reldoc-0.5.0-x86_64-unknown-linux-gnu.zip) | `sha256sum reldoc-0.5.0-x86_64-unknown-linux-gnu.zip` |
| [macOS on Apple silicon](https://github.com/DattaDhebe/reldoc/releases/download/v0.5.0/reldoc-0.5.0-aarch64-apple-darwin.zip) | `shasum -a 256 reldoc-0.5.0-aarch64-apple-darwin.zip` |

Extract to a new directory. Inside `reldoc-0.5.0` run `.\reldoc.exe --version` on Windows or `./reldoc --version` on Linux and macOS. Expect `reldoc 0.5.0`. Add the directory to PATH and update your MCP client if needed. The Windows executable includes the Visual C++ runtime. Upgrading from v0.4 requires no changes to policies, device files or MCP requests.

The native ZIP includes source, examples, the MIT license and dependency notices. Standalone APK checks work offline. For device-targeted app bundles, follow the [Java and bundletool instructions](docs/android.md).

## Install from source

Install [Rust with rustup](https://rustup.rs/) and a native linker for your platform. This checkout pins stable Rust 1.101.0 and includes `Cargo.lock`. Run these commands from the repository root in a POSIX shell or PowerShell.

```sh
cargo install --locked --path .
reldoc --version
```

<details>
<summary>Set up PATH, build a portable ZIP or uninstall RelDoc</summary>

Add Cargo's bin directory to PATH if needed. It is normally `~/.cargo/bin` or `$HOME\.cargo\bin`. To remove the installed executable, run `cargo uninstall reldoc` and remove any MCP client entries. You can also run `cargo build --locked --release` and use the binary in `target/release` directly. No package or hosted service is required.

For a portable copy, run `node scripts/package.mjs` from a clean Git checkout with Node 24. It writes a local ZIP under the Cargo target directory with the native executable, matching source, examples, documentation and license files. Extract the ZIP and run `./reldoc` or `.\reldoc.exe` from its top-level folder. To remove a portable copy, remove the extracted folder after saving any reports there.

</details>

## Set up a release check

After [installing RelDoc](#download-a-native-build), use a fresh working directory. Run each line separately in PowerShell or a POSIX shell. This first run uses **simulated APKs**. Expect exit codes **0, 0, 0, 1, 0**. Continue after the intentional failure.

```sh
reldoc init --out config --locale en
reldoc doctor --mode apk --locale en --format json
reldoc demo --out demo
reldoc compare demo/good.apk demo/broken.apk --policy config/android.json --devices config/devices --locale en --format json
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy config/android.json --devices config/devices --locale en --format json
```

Look for `NATIVE_MISSING` on `armv7-es` at `lib/armeabi-v7a/libvoice.so`, then `resolved` in `verification.changes`. Remove `--format json` for text. `init` requires a new or empty directory and refuses to overwrite your edits.

### Read the release decision at a glance

With the files from the quick start, run the following commands separately. The first returns 1 and the second returns 0.

```sh
reldoc compare demo/good.apk demo/broken.apk --policy config/android.json --devices config/devices --format summary
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy config/android.json --devices config/devices --format summary
```

`--format summary` shows current blockers first, with up to eight details. In verification, the counts and ZIP size change describe the **rebuild against the original baseline**. The change counts show what happened to the candidate's findings. A successful repair of the simulated APKs gives this result.

```text
RelDoc · Rebuild · pass · exit 0 · SIMULATED

- Blockers 0 · Warnings 0 · Δ ZIP +0 bytes
- Supported profiles 4 · Unsupported 0 · Unknown 0
- Resolved 1 · Persistent 0 · New 0 · Unverified 0
- [resolved] NATIVE_MISSING · armv7-es · base / lib/armeabi-v7a/libvoice.so
```

If a rebuild selects a different ABI, the original path may remain **unverified**. Read the explanation before retrying. Exit 2 can occur even with zero current blockers. See the [verification rules](docs/policy.md#verdict-and-verification). Text and Markdown show up to 20 size changes. Use `--format json` for the complete size list and automation.

### Read a decision in your language

Run these commands with the files above. The comparison exits 1 for the missing ARMv7 library. Verification exits 0 after it returns.

```sh
reldoc --locale ar --help
reldoc compare demo/good.apk demo/broken.apk --policy config/android.json --devices config/devices --format summary --locale es-MX
reldoc verify demo/good.apk demo/broken.apk demo/fixed.apk --policy config/android.json --devices config/devices --format summary --locale ar-EG
```

`--locale` controls the report. The device profile still decides which APKs to select, in the specified order of ABIs and languages. You can read the same decision in [Spanish](examples/output/verify-es.md) or [Arabic](examples/output/verify-ar.md) without changing the technical paths, finding IDs or byte counts. These example reports use the archive demo without device profiles.

Before using your own builds, review all four device files, the [required profile names](docs/policy.md#require-device-support) and the library rules. Replace the example `libvoice.so` in `config/android.json` or use `config/flutter.json` for a Flutter release with `libflutter.so` and `libapp.so`. Keep the same configuration for comparison, verification and [CI](examples/ci).

`doctor` only checks setup. Standalone APKs need no Java. For genuine bundle selection, [provision Java and bundletool](docs/android.md) and run `reldoc doctor --mode aab-device` first. Correct any reported issue and repeat before comparing AABs.

## Five-minute offline demo

After [installation](#install-from-source), choose a new output directory. The demo creates **simulated APKs** with inert payloads. It runs without Java, a phone, an account or a network connection.

Expect `compare` to return **1** for the missing ARMv7 library. Then `verify` returns **0** when the rebuilt APK restores it.

### POSIX shell

```sh
reldoc demo --out ./demo
reldoc inspect ./demo/good.apk
reldoc compare ./demo/good.apk ./demo/broken.apk --policy ./demo/policy.json --format json || test "$?" -eq 1
reldoc verify ./demo/good.apk ./demo/broken.apk ./demo/fixed.apk --policy ./demo/policy.json
```

### PowerShell

```powershell
reldoc demo --out .\demo
reldoc inspect .\demo\good.apk
reldoc compare .\demo\good.apk .\demo\broken.apk --policy .\demo\policy.json --format json
if ($LASTEXITCODE -ne 1) { throw 'Expected an ARMv7 packaging failure' }
reldoc verify .\demo\good.apk .\demo\broken.apk .\demo\fixed.apk --policy .\demo\policy.json
if ($LASTEXITCODE -ne 0) { throw 'Verification failed' }
```

[View the JSON comparison](examples/output/compare.json) · [Read the Spanish Markdown report](examples/output/verify-es.md)

Use `--locale es-MX` for Spanish, `--locale ar-EG` for Arabic and `--format markdown` for a shareable report. Unsupported languages and missing finding translations fall back to English.

## Check real releases

The Rust CLI and all eight [MCP tools](docs/mcp.md) use the same analysis. Read the results in the terminal or export JSON or Markdown.

- **APKs** — Compare standalone builds using `reldoc compare old.apk new.apk --devices examples/devices --policy policy.json`. Partial split installations need the original AAB.
- **AABs** — Follow the [JDK 17 and bundletool 1.18.3 guide](docs/android.md) to build genuine bundles from source, inspect their manifests and select matched splits. Without `--devices` an AAB comparison covers the archive alone. A requested check with unavailable tools returns 2.
- **Flutter** — Use `reldoc compare old.apk new.apk --flutter` for release-mode `libflutter.so` and `libapp.so`. The preset also works with bundles. Use explicit per-module and per-ABI rules for exceptions.
- **Attribution** — [Export Gradle evidence](docs/ownership.md) or supply a versioned Flutter package map with `--ownership map.json`. Unique matches must bind the shipped file and the build by digest. A dependency update alone cannot explain a regression.

### Compare Android bundles

Use a full JDK 17 and bundletool 1.18.3. Follow the [Android walkthrough](docs/android.md) to configure both tools and create the sample bundles. Run these commands separately from the repository root. The comparison intentionally exits 1. Continue to verification.

```sh
reldoc doctor --mode aab-device
reldoc compare target/android/good.aab target/android/broken.aab --devices examples/devices --policy examples/android/policy.json --format summary
reldoc verify target/android/good.aab target/android/broken.aab target/android/fixed.aab --devices examples/devices --policy examples/android/policy.json --format summary
```

The four-device example reports `NATIVE_MISSING` on `armv7-es`, then `resolved` and exit 0 after the repair. To check your app, substitute your own bundles, device directory and policy. Keep the original baseline for verification. Use `--format json` for split names and estimated download bytes.

With at least two eligible profiles on one build, RelDoc uses one Java process for device selection. Each device gets its own extraction and size estimate. A single eligible profile or a Java runtime without `jdk.compiler` uses individual commands. Nothing is reused between runs. [Troubleshoot incomplete or slow checks](docs/troubleshooting.md).

## Connect an agent

Create the [demo files](#five-minute-offline-demo), then [configure Codex or VS Code](docs/mcp.md#client-configuration) to launch `reldoc mcp --root ./demo` from the parent directory. Try this request in your client.

> Compare `good.apk` with `broken.apk` using `policy.json`. Which native library is missing? Verify the fix in `fixed.apk` and suggest a device test.

The server waits for stdio requests, reads files under the configured root and returns reports in memory. Keep the root narrow. A connected client may share app metadata, file names, sizes and findings with its AI provider.

## Use in CI

The [copyable GitHub Actions workflow](examples/ci) checks prebuilt APKs and writes the affected profiles, evidence, original exit code and a verification command to the job summary. Choose English, Spanish or Arabic in the workflow or set [`RELDOC_LOCALE`](examples/ci/README.md#summary-language) in an existing job. Codes `1` and `2` both stop the job.

After provisioning the [Android tools](docs/android.md), a POSIX step can preserve the report and forward the original status.

```sh
status=0
reldoc compare previous.aab candidate.aab --devices examples/devices \
  --policy release-policy.json --deny-warnings --format json > review.json || status=$?
exit "$status"
```

| Exit | Meaning |
| --- | --- |
| 0 | Requested checks completed without blockers |
| 1 | A policy failure was confirmed |
| 2 | Input is invalid or required evidence is missing. Known findings remain visible in incomplete reports |

Inspect the [policy defaults, warning handling and verification states](docs/policy.md), [archive limits](docs/archive.md) and [versioned schemas](schemas/v1). Exact archive bytes, compressed entry changes and estimated device downloads answer different questions. A download budget compares the two upper bounds. Equality passes.

## Verify or contribute

**Help review a translation.** Follow the [Spanish](docs/reviews/es.md) or [Arabic](docs/reviews/ar.md) exercise. Check that an incomplete analysis, a confirmed failure and a verified repair are easy to tell apart. [Screen-reader walkthrough](docs/screen-reader.md) · [RelDoc roadmap](docs/ROADMAP.md)

[![RelDoc CI](https://github.com/DattaDhebe/reldoc/actions/workflows/ci.yml/badge.svg)](https://github.com/DattaDhebe/reldoc/actions/workflows/ci.yml) · [Verification results](docs/verification.md) · [Troubleshooting](docs/troubleshooting.md) · [Add a translation](docs/es.md#añadir-un-idioma)

With Node.js 24, run `node benchmarks/check.mjs`, `node benchmarks/v2/check.mjs`, `node benchmarks/performance/check.mjs` and `node benchmarks/peers/charts.mjs` to audit the saved evidence and charts offline. Follow the [original benchmark](docs/benchmark.md#reproduce-the-measurement), [public APK benchmark](docs/benchmark-v2.md#reproduce), [multi-device timing](docs/performance.md#reproduce) and [tool comparison](docs/comparison.md#reproduce-the-comparison) instructions for fresh measurements.

Run `node scripts/verify.mjs` from a provisioned checkout. The [verification guide](docs/verification.md) covers prerequisites, optional external fixtures, clean builds and results. [CI](.github/workflows/ci.yml) runs checks on Windows, Linux and macOS plus a separate Linux Android job.

Keep reproductions small and redistributable. Exclude private app builds, signing material, user data and logs. RelDoc does not execute the inspected app or run its build scripts. Analysis uses no telemetry or upload.

[MIT license](LICENSE) · [Third-party notices](THIRD_PARTY.md) · [MVP specification](docs/MVP.md) · [Datta Dhebe](https://github.com/DattaDhebe)

**Sponsor RelDoc** · [Monthly](https://github.com/sponsors/DattaDhebe) · [One-time](https://github.com/sponsors/DattaDhebe?frequency=one-time) · [Brave Rewards (BAT)](https://github.com/DattaDhebe#brave-rewards)
