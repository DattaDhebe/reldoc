# Reproduce the release checks

Use the root of a clean local checkout. The [workflow](../.github/workflows/ci.yml) separates provisioning from analysis. The offline demo and normal use of the installed CLI do not require Node, a Gradle distribution, a Flutter SDK or an account.

Give independent source checkouts separate Cargo target directories. If `CARGO_TARGET_DIR` is shared across checkouts, point it to a new directory for the current checkout or use Cargo's per-checkout default. The verification script checks the executable version against Cargo metadata before running release examples.

## One verification command

1. Install Rust with rustup, a platform linker and Node.js 24. This project pins Rust 1.101.0 with rustfmt and Clippy. Run `cargo fetch --locked` once to fill the local cache.
2. Follow [the Android instructions](android.md) to install the three Android target libraries, Java 17 and the pinned JAR. Set `RELDOC_BUNDLETOOL` to the absolute JAR path. Set `RELDOC_JAVA` to the absolute executable if Java is outside PATH. A writable, executable temporary directory is required. The suite builds the sample from source.
3. To repeat the additional Gradle and Flutter checks, supply the two inputs described below. The main CI Android job supplies both and fails on any error.
4. Run the following in PowerShell or a POSIX shell.

```sh
node scripts/verify.mjs
```

The script runs the following steps in order, stops on failure and checks the expected demo exit codes. The first test pass intentionally defers the five tests with external prerequisites. The later commands run them explicitly. To repeat just the portable checks on a provisioned machine, use `node scripts/verify.mjs --offline`. This explicitly omits the real Android suite.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-features
cargo build --locked --release
```

The release CLI regenerates all seven schema documents and the example reports in memory and checks them against the tracked files. The demo runs in a fresh directory with spaces, Japanese and Arabic characters. The script also runs `node scripts/first-use.mjs` and `node --test scripts/ci-example.test.mjs` against the resulting binary. See the [v0.2 verification record](v0.2.md) for M–Q. The external tests can also be run separately.

```sh
cargo test --locked --test doctor -- --ignored --nocapture
cargo test --locked --test android -- --ignored --nocapture
cargo test --locked --test mcp j_l_real_bundletool_over_stdio -- --ignored --nocapture
cargo test --locked --test flutter -- --ignored --nocapture
cargo test --locked --test ownership real_gradle -- --ignored --nocapture
```

For the standalone MCP command, first build the source sample and point `RELDOC_SAMPLE_DIR` at its output per [the client guide](mcp.md). The verification script handles this automatically. The regular tests already drive all eight tools through stdio with a real client and validate the input and output schemas.

### Additional inputs used by CI

- Set `RELDOC_GRADLE` to the absolute directory of an unpacked [Gradle 8.14.3 binary distribution](https://downloads.gradle.org/distributions/gradle-8.14.3-bin.zip). SHA-256 is `bd71102213493060956ec229d946beee57158dbd89d0e62b91bca0fa2c5f3531`. The integration uses an isolated Gradle home, a local test AAR and the original [export task](../examples/ownership/export.gradle). The analyzer itself never invokes Gradle.
- Set `RELDOC_FLUTTER_APK` to the absolute path of `LocalSend-1.17.0-android-arm64v8.apk` from [LocalSend 1.17.0](https://github.com/localsend/localsend/releases/tag/v1.17.0). Its measured SHA-256 is `2c7f5fd4872da25115bb8e5e62f92de94dda47b0f249ff387ac667b13871dc3e`. The test checks the file size and digest before reading its packaging, then omits the AOT library in a disposable local copy. It never installs, signs, executes or redistributes the app. Refer to the [upstream license](https://github.com/localsend/localsend/blob/v1.17.0/LICENSE).

The [workflow](../.github/workflows/ci.yml) contains the exact download URLs and checksum checks for Linux. The Flutter release is an extra interoperability test. RelDoc's original mobile fixtures, simulated demo and unit tests do not depend on that release.

## Version 0.5.0

The local Windows x64 GNU build used the working tree based on `v0.4.0` (`f1ec2b3`). Two locked release builds in separate Cargo target directories produced the same executable SHA-256, `8fb28e2e21aae8dde1ab9ab90cdc4d3a41b502302930ed5a0d9207891dcf2124`. See the [Windows verification log](evidence/windows-0.5.0.txt) and [raw performance samples](../benchmarks/performance/windows.json).

| Check | Local result |
| --- | --- |
| CLI, eight MCP tools, schemas and integrations | 68 Rust tests passed, including the five external checks with the pinned Android tools, LocalSend and Gradle. The three locale runs selected the same ARMv7 splits. Verification marked the missing library resolved. |
| Node and browser checks | 17 CI example tests, 66 benchmark, demo and packaging tests, and 18 Edge tests passed. The browser checks included 48 axe scans across languages, sizes and page states. |
| Timing and correctness | All 60 primary samples and eight alternating samples matched their reference reports. The 16-profile warm median dropped by 86.6% in the full study and 78.1% in the separate alternating study. The reference and the new build agreed on all six additional failure and recovery scenarios. A reduced Java 17 runtime without the compiler module returned the same four-profile report. |
| Frozen benchmarks | All 1,555 original cases and 123 public APK benchmark cases matched. All 72 repeats agreed. The prediction, repeat and summary files matched the frozen hashes. Historical peer measurements are unchanged. |
| Platform scope | The local GNU build ran on Windows x64. Linux x86-64 and macOS ARM64 passed cross-compilation checks for all Rust targets. Native results are listed separately below. |

### Native checks for v0.5.0

The [main branch workflow](https://github.com/DattaDhebe/reldoc/actions/runs/52365782409) passed on Windows, Linux and macOS, including the separate Android job. The [tag workflow](https://github.com/DattaDhebe/reldoc/actions/runs/52365789918) used the same [commit](https://github.com/DattaDhebe/reldoc/commit/c72fd4f91e6834f2699a340ab903cdfba60ee849). Each host built its own sample. For the same input files, English, Spanish and Arabic returned identical splits and estimates. The ARMv7 checks all blocked the candidate with exit 1 and verified the repair with exit 0.

| Native Android sample test | Baseline estimate | Candidate estimate | Difference |
| --- | ---: | ---: | ---: |
| [Windows x64](https://github.com/DattaDhebe/reldoc/actions/runs/52365789918/job/161968982732) | 9,253 bytes | 8,807 bytes | −446 bytes |
| [Linux x64](https://github.com/DattaDhebe/reldoc/actions/runs/52365789918/job/161968983120) | 9,218 bytes | 8,787 bytes | −431 bytes |
| [macOS ARM64](https://github.com/DattaDhebe/reldoc/actions/runs/52365789918/job/161968983235) | 9,253 bytes | 8,807 bytes | −446 bytes |

The differences between hosts come from different sample builds. Use the same files to check locale parity. The [download budget test](android.md#reproduce-the-one-byte-boundary) explains how to use each build’s own estimate.

The new [MCP example](mcp.md#multi-device-bundle-reviews) also ran locally against four real profiles with `ar-EG`. Both `check_device_compatibility` and `check_native_libraries` returned four profiles and exit 1. The ARMv7 device still received its APKs, but `libvoice.so` was missing. Adding `fixed.aab` to `verify_fix` resolved the finding and returned exit 0.

### Published downloads

The [release job](https://github.com/DattaDhebe/reldoc/actions/runs/52365789918/job/161974932289) published [v0.5.0](https://github.com/DattaDhebe/reldoc/releases/tag/v0.5.0) on 28 December 2026 UTC. We downloaded the three public ZIPs and checked each SHA-256 against [SHA256SUMS](https://github.com/DattaDhebe/reldoc/releases/download/v0.5.0/SHA256SUMS). Each archive included the executable, dependency license notices and all 226 files from the tagged source, including the MIT license. All 226 source files matched byte for byte in each ZIP.

| Package | Verified ZIP SHA-256 |
| --- | --- |
| Windows x64 MSVC | `886a18b35ac2e939e14740e72ad4503b8f66044ff0facbc815ae199755e90783` |
| Linux x64 | `2ef5c2805cba7863198901e42c208c3a72754b1f913ff267ba59b3a24d03e0fc` |
| macOS ARM64 | `af828e013da223bd5e320c922156c2af65145840f3071d2af6a9c7c3d99fd4d0` |

The native jobs exercised the extracted packages on each platform before publication. After download, the Windows MSVC executable reported `reldoc 0.5.0` and passed the three first-use walkthroughs again. These ZIP checksums differ from the SHA-256 of the standalone Windows GNU executable used in the timing study.

### Reproducing the v0.5 checks

The [performance protocol](performance.md) compares the v0.4.0 executable with the local v0.5.0 source build on identical bundles and policies. Use the [original Android walkthrough](android.md) to build the sample once. Run `node benchmarks/performance/equivalence.mjs BEFORE AFTER target/android` to compare both CLIs with a rejected device, changed ABI priority, optional and strict policy settings, different content at the same path and a mismatched JAR.

The [Spanish review](reviews/es.md) and [Arabic review](reviews/ar.md) include the same incomplete, blocked and repaired exercise. `scripts/first-use.mjs` runs those exact commands, compares the policy and checks the three exits. Fluent human review remains pending. See the [screen-reader tests](screen-reader.md) for speech and keyboard coverage.

Live [NVDA checks](evidence/nvda-0.5.0.txt) matched 15 browser objects and 12 CLI lines in a read-only viewer. The revised binary reproduced the same 12 lines. The private Windows desktop confirmed none of the 15 automatic announcements. On Linux, the [Orca run at `378f455`](https://github.com/DattaDhebe/reldoc/actions/runs/52368208434/job/161977269243) matched [all 12 expected phrases](evidence/orca-0.5.0.txt) after keyboard actions. Terminal interaction and human listening remain open.

## Release 0.4.0

Use the [multilingual verification record](v0.4.md) to reproduce the CLI, MCP, device delivery and browser checks. Follow the [original benchmark](benchmark.md) and the [public APK benchmark](benchmark-v2.md) to repeat the frozen evaluations. The browser checks have separate development dependencies and run in the Linux job. Windows and macOS also exercise genuine device splits with the pinned Android tools.

## Release 0.3.1

The v0.3.0 Windows MSVC ZIP passed on the hosted development runner. On a Windows host without `VCRUNTIME140.dll`, the same verified executable failed to start with code `0xC0000135`. Its import table contained that library. The v0.3.1 packaging command builds for the explicit MSVC target with Rust's [static C runtime option](https://doc.rust-lang.org/reference/linkage.html#static-and-dynamic-c-runtimes). This affects the portable package only.

Run `node --test scripts/windows-runtime.test.mjs` to exercise the package guard. From a clean Windows MSVC checkout, run `node scripts/package.mjs`, extract the resulting ZIP to a new directory and run `.\reldoc.exe --version` on a host without the redistributable. Expect `reldoc 0.3.1`. The tag workflow also runs `scripts/first-use.mjs` against each extracted binary. The [v0.3.0 benchmark evidence](#release-030) remains frozen.

## Release 0.3.0

The [v2 measurement](../benchmarks/v2/run.json) used the Windows x86-64 GNU release build at `9d84a1f` on 28 December 2026. Rust 1.101.0, Node 24.22.3, Temurin 17 and bundletool 1.18.3 were provisioned locally. The Rust analyzer and MIT license are unchanged from `v0.2.1`.

The [Windows verification log](evidence/windows-0.3.0.txt) records **57 passing Rust tests and 69 passing Node tests**. The first sandboxed Android run failed at `build-apks`. Running the suite with access to the host's temporary directories passed all five external integrations with the same tools and inputs. The extracted Windows GNU ZIP also passed the English and Spanish first-use checks and the offline v2 audit.

The [hosted run at `7b7d8a1`](https://github.com/DattaDhebe/reldoc/actions/runs/52259986976) passed on Windows x64, Linux x64 and macOS ARM64. The [Linux Android job](https://github.com/DattaDhebe/reldoc/actions/runs/52259986976/job/161611212427) measured all 1,555 v1 cases. It found 601 passes, 805 blocks and 149 incomplete outcomes. All 1,593 blocking findings matched, with no false positives or false negatives. The peer timings remain the original measurements.

| Roadmap requirement | Measured result | Reproduction |
| --- | --- | --- |
| Whole-project coverage | Seven projects including two Flutter apps, 21 upstream releases, 14 pairs and five profiles. The two held-out projects contributed 35 cases. | [Sources and APK hashes](../benchmarks/v2/sources.json) and [case plan](../benchmarks/v2/cases.jsonl) |
| Independent labels before predictions | Separate AI reviewer, AAPT2 and JDK ZIP inspection. No disagreements remained at freeze. Human review remains open. | [Review](../benchmarks/v2/REVIEW.md), [frozen hashes](../benchmarks/v2/freeze.json) and `node benchmarks/v2/check.mjs` |
| Decisions and blocking findings | 122/122 decisions and 28/28 blocking findings. No false positives or false negatives. All 80 clean-baseline cases matched. The generated incomplete case returned 2. | [Breakdown by project, origin, split and baseline](../benchmarks/v2/report.md) |
| Exact paths and repairs | Found 12/12 candidate and 6/6 fix paths. All 15 state transitions matched, including one unverified path. All missing mandatory paths were controlled omissions. | [Predictions](../benchmarks/v2/predictions.jsonl) and [group summary](../benchmarks/v2/summary.json) |
| Real regressions and repeatability | All 72 repeat comparisons matched. The next release of both NewPipe and Neo Store kept the higher minimum SDK. Neither held-out project introduced a new upstream support loss. | [Repeat observations](../benchmarks/v2/repeats.jsonl) and [commands for both original pairs](benchmark-v2.md#reproduce) |

For a fresh run, use the [benchmark instructions](benchmark-v2.md#reproduce). Release tags also require the Linux job to regenerate the Windows observations byte for byte before publication. See [how packages are verified](releases/README.md).

## Release 0.2.1

The [v0.2.1 tag workflow](https://github.com/DattaDhebe/reldoc/actions/runs/52256949468) passed all three native jobs, Android integration and publication at `2ea1c1d`. The [release](https://github.com/DattaDhebe/reldoc/releases/tag/v0.2.1) includes three platform ZIPs and `SHA256SUMS`. A separate download check matched all three checksums and all 153 tracked files per ZIP to the tagged sources.

All **57 Rust tests** passed, including the five integrations with external inputs. The 37 Node tests also passed, including 15 CI example tests. Formatting, Clippy with warnings denied, schema and example checks, Actionlint, the browser demo, challenge and peer chart audits passed.

The Windows x86-64 GNU run on 2026-12-28 used implementation `3cffd38`. The [local verification log](evidence/windows-0.2.1.txt) records the checks. The [English](../README.md#read-the-release-decision-at-a-glance) and [Spanish](es.md#lee-la-decisión-en-la-terminal) examples are also exercised in `node scripts/first-use.mjs`. The script checks the summary against the JSON findings and compares the English example with the README. Both worked with an installation under a temporary prefix, which was then removed.

| Scenario | Result |
| --- | --- |
| Rebuild selects a different ABI | Exit 2 and an explanation naming the old path, new ABI and retry step. Tested with both required and optional files. |
| Rebuild drops support introduced by the candidate | Exit 1 with the original baseline status, candidate ABI and `SUPPORT_LOST`. The file remains unverified. |
| Many missing profiles plus a confirmed failure | The terminal summary kept the confirmed blocker visible, reported the omitted count and returned 2. |
| Candidate was broken and the rebuild fixed it | The summary showed zero current blockers and one resolution. The real selected ARMv7 split restored `libvoice.so`. |
| English and Spanish CI | The example returned the original CLI code. Tests include persistent findings, unverified files and a mixed incomplete result. |

The release binary reproduced the frozen [v1 benchmark](benchmark.md) predictions and summary byte for byte. These results describe the existing corpus. The new cases above are separate regression tests. Linux x86-64 and macOS ARM64 passed `cargo check` for all targets locally. The tag workflow subsequently ran the native tests on both hosts.

## Acceptance evidence

See [v0.2 results and reproduction commands](v0.2.md) for the original M–Q milestone. The following table and logs document the v0.1 baseline.

The [Windows verification log for the benchmark engine](evidence/benchmark-windows-2026-12-27.txt) records 38 passing tests, the four AAB hashes, measurements and CLI/MCP results. This includes 34 portable tests and four integrations with external inputs. All eight tools preserved an incomplete result even when a page contained no findings. The normal checkout and a fresh source archive built in a separate Cargo target directory produced release executable SHA-256 `44fd843046500d1c71fb2ed1f36ae747b2f5e9251b1a0b7e793620e5139523bb`. The [release decision benchmark](benchmark.md) and its evaluator tests run separately from `node scripts/verify.mjs`.

The [earlier Windows log](evidence/windows-2026-12-27.txt) covers the initial implementation at `882b001`. Installation, demo and removal were checked with a temporary Cargo installation prefix. The GitHub Actions workflow passed actionlint 1.7.12.

The following observations come from Windows x86-64 GNU runs on 2026-12-27 with Rust and Cargo 1.101.0, Node 24.22.3, the official rmcp 3.17.0 SDK, Temurin 17.0.21.1+2, bundletool 1.18.3 and Gradle 8.14.3. The [test sources](../tests) assert the results against the compiled executable.

| Case | Observed result | Reproduction |
| --- | --- | --- |
| A | Identical demo inputs gave the same JSON on repeat, zero deltas and no ownership claims. Two independent Android sample builds matched by SHA-256 and repeated analysis matched | `tests/cli.rs` and `tests/android.rs` |
| B | Only `armv7-es` lost `lib/armeabi-v7a/libvoice.so` from the set containing `base-armeabi_v7a.apk` and `base-master.apk`. Exit 1 | Android and CLI |
| C | Pure Java and optional removal passed. Promoting the optional warning failed. A real Flutter APK passed with both release libraries, and the copy missing `libapp.so` failed | CLI and `tests/flutter.rs` |
| D | Raising minSdk to 29 on an API 28 profile reported support loss without a missing-file diagnosis | CLI |
| E | Both ARM64 estimates grew from 5,729 to 72,125 bytes. x86-64 stayed at 5,679 and ARMv7 at 9,253. A 66,396-byte budget passed and 66,395 failed | Android and the engine upper-bound unit test |
| F | Absent, stale or ambiguous evidence never selected an owner. A Gradle resolution and the matching shipped bytes verified `org.example:voice@1.2.3` | `tests/ownership.rs` and CLI |
| G | Restoring the library resolved the original finding. Persistent, newly introduced and lost-coverage cases rejected the rebuild | CLI and Android |
| H | Missing Java or JAR, malformed configuration sent to real bundletool, corruption, application mismatch and an isolated master split returned 2. A budget without estimates preserved the native failure | Android, CLI and archive tests |
| I | UTF-8 and right-to-left names worked. English, Spanish regional fallback and an untranslated locale preserved IDs, ordering, numbers and verdicts | CLI and MCP |
| J | A subprocess client initialized the server, discovered eight tools and matched paged results to CLI JSON. Invalid requests, cancellation and UTF-8 fragments were exercised. Genuine AAB selection and verification also matched | `tests/mcp.rs` |
| K | Boundary, oversized input, unsafe ZIP and decompression checks rejected inputs without mutation. A Windows junction to a sibling directory was also rejected in a local check | MCP, CLI and archive tests |
| L | Compiled native ELF payloads and Android protobuf manifests produced real AABs. Device extraction confirmed the ARMv7 regression and three-build verification returned 0 | `tests/android.rs` |

The Windows sandbox initially denied Java access to the staged JAR during AAPT2 extraction. The analyzer correctly returned 2. The real checks then ran with normal OS temporary-directory access. This run used a local source checkout with cached dependencies. No repository publication or hosted workflow execution was performed.

## Build and platform scope

The release build uses a locked graph, the pinned stable compiler and deterministic Windows linker timestamp options. Compare executable hashes using the same compiler, Cargo home, host, linker, flags and directory layout. With GNU binutils on Windows, placing the target directory on the other side of the Rust installation in lexical path order changed the PE import table ordering. The resulting programs behaved identically but their bytes differed. Keep build directories under the same parent for the repeat check. Cross-platform byte identity is outside this measurement.

On Windows the independent build can use `cargo build --locked --release --target-dir target/repro` followed by `Get-FileHash target/release/reldoc.exe, target/repro/release/reldoc.exe`. On Linux use `sha256sum target/release/reldoc target/repro/release/reldoc` after the same build command. On macOS use `shasum -a 256` with the same two paths.

Use `node scripts/package.mjs` at the root of a clean Git checkout for a native ZIP. The script builds the CLI, reads the active dependency graph, collects license files and runs `git archive` against HEAD. It prints the ZIP path and SHA-256 and never uploads the archive. Use the default native Cargo target and a recent Git with `--add-file` support.

The Linux x86-64 and macOS ARM64 Rust targets also passed the following compilation check after installing their standard libraries.

```sh
cargo check --offline --locked --workspace --all-targets --target x86_64-unknown-linux-gnu --target aarch64-apple-darwin
```

The workflow runs native tests on Windows, Linux and macOS. It also declares a separate unconditional Linux Android integration job. A repository administrator can select its check in branch protection. The CLI never uses personal signing keys, runs the inspected app or measures runtime behavior. Play Store delivery and real device performance need independent verification.

To refresh generated files after a reviewed change, run `cargo build --release --locked`, `node scripts/samples.mjs` and `node scripts/notices.mjs`. Review diffs before committing. Keep private builds out of the repository.
