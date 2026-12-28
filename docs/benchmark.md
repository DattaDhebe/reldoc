# Release decision benchmark v1

For checks across seven independently maintained projects, see the [v2 APK benchmark](benchmark-v2.md). Its scores and cases are kept separate from v1.

The [v0.2 rerun](v0.2.md#benchmark) reproduced the frozen predictions. Required profile cases are separate integration tests. The peer timings in the [comparison](comparison.md) describe the v0.1 measurements.

The Windows x86-64 run on 2026-12-27 matched all **1,555** expected exits and blocking sets. The 1,406 decidable cases reached **100% precision, 100% recall and 100% accuracy**. All 149 incomplete or invalid inputs returned 2. These results describe this corpus. The small number of real applications limits conclusions about other releases.

| Scope | Cases | Correct passes | Correct blocks | Correct incomplete or invalid | Missed or extra blockers |
| --- | ---: | ---: | ---: | ---: | ---: |
| Synthetic standalone APK | 1,476 | 580 | 790 | 106 | 0 |
| Synthetic archive-only AAB | 60 | 9 | 9 | 42 | 0 |
| Source-built AAB and original Flutter release | 16 | 12 | 3 | 1 | 0 |
| Modified Flutter release | 3 | 0 | 3 | 0 | 0 |
| **Total** | **1,555** | **601** | **805** | **149** | **0** |

The clean baseline subset had 1,056 decisions. All 615 new blocking regressions and all 441 clean outcomes were classified correctly. Decision coverage was 100% for both the subset and the full decidable set. The three-class confusion matrix had diagonal counts of 601, 805 and 149 and zeros elsewhere.

The 1,238 comparisons and 317 verifications contained 1,593 blocking findings across the scored stages. RelDoc reported all 1,155 mandatory missing paths, 312 promoted optional losses, 124 losses of support and two download budget violations. Finding precision and recall were both 100%. All **798 of 798** mandatory cases had every required path at the right stage and the correct exit. This includes 326 initial and 829 final missing-path findings. The 149 incomplete or invalid outcomes comprised 96 APK budget requests, 42 uncertain module checks, ten invalid inputs and one unavailable Java executable. Sixty incomplete results retained confirmed final blockers.

For example, the ARMv7 Spanish profile received `base-master.apk` and `base-armeabi_v7a.apk` from both builds. The latter build lacked `lib/armeabi-v7a/libvoice.so` and the rebuild restored it. On both ARM64 profiles the independent download estimates increased from 5,729 to 72,125 bytes. Budgets of 66,396 and 66,395 bytes returned 0 and 1 respectively. The unmodified Flutter release passed. Removing both release libraries produced two distinct mandatory findings on ARM64.

## Measurement record

![Distribution of RelDoc results for the 1,555 frozen cases](../assets/benchmark.svg)

See the [separate tool comparison](comparison.md) for observations shared with bundletool, Diffuse and APKEditor. The other tools do not receive a score on this release policy dataset.

The expected cases were frozen at `3f2a9c9` before the first evaluation. The engine is recorded at `d1a6cce`. The published [provenance](../benchmarks/v1/provenance.json) and scores come from a clean source archive of `6d983837ddb7d57cca159779eb3e29cc65611f15`. The second run used stricter checks on the reported evidence and scored the clean baseline subset separately. Both executions produced byte-identical prediction files. The labels and engine were unchanged between runs.

The [Windows verification record](evidence/benchmark-windows-2026-12-27.txt) covers Rust 1.101.0 on the GNU x86-64 target. The benchmark used Node.js 24.22.3, Temurin 17.0.21.1+2 and bundletool 1.18.3. Excluding deliberately faulted inputs, the 1,555 plans reused 391 distinct artifact byte sequences in 945 distinct ordered build pairs or triples. Different policies or device configurations can legitimately yield different decisions on the same builds.

| File | SHA-256 |
| --- | --- |
| Windows executable | `44fd843046500d1c71fb2ed1f36ae747b2f5e9251b1a0b7e793620e5139523bb` |
| Frozen labels | `25ce0978d7acd9db5bda2eb2319f4184f40b7222506f47b054b2b78fad1773ba` |
| Predictions including reference measurements | `37a6696a357281871a56f01d366251f647d29adc96c2a0abad72df0cfe6cd773` |

## Reproduce the measurement

From a checkout with Node.js 24, audit the [frozen labels](../benchmarks/v1/labels.jsonl), [predictions](../benchmarks/v1/predictions.jsonl) and [published scores](../benchmarks/v1/summary.json) offline. No Android installation is needed for this step.

```sh
node --test benchmarks/score.test.mjs
node benchmarks/check.mjs
```

For a fresh evaluation, provision the [Rust and Java tools](verification.md#one-verification-command), [Android targets and bundletool](android.md) and [LocalSend APK](verification.md#additional-inputs-used-by-ci). Use the exact release and checksums from those instructions. Set `RELDOC_BUNDLETOOL` and `RELDOC_FLUTTER_APK` to absolute paths. Set `RELDOC_JAVA` when Java 17 is outside PATH. Gradle is only needed for the separate attribution tests.

```sh
cargo fetch --locked
cargo build --locked --offline --release
node benchmarks/run.mjs
node benchmarks/report.mjs
```

The runner verifies the generated test plans against the frozen labels **before** launching RelDoc. Each row runs the release CLI as a separate process and reads the exit code and JSON. Timeouts, unexpected process errors, missing rows or duplicate identifiers stop evaluation. The runner writes `predictions.jsonl`, `summary.json` and `provenance.json` under `target/benchmark`. Compare the per-row results and SHA-256 values with the published files. A difference in the local toolchain or signing inputs can change measurements. The benchmark computes exact budget boundaries from the reference on that machine.

For development, `node benchmarks/run.mjs --synthetic` runs only the synthetic corpus and writes to `target/benchmark-synthetic`. Its full-suite gate remains false. The [CI workflow](../.github/workflows/ci.yml) checks published scores on three operating systems and runs the full benchmark in the Android job.

## Independent labels and case mix

A case is one comparison or three-build verification with one policy and one profile. A verification counts once for its final decision. Both the original and rebuilt comparisons contribute to finding-level scores.

| Cases | Source | Reference |
| ---: | --- | --- |
| 1,476 | Synthetic standalone APKs | A separate author used the MVP and policy documents without reading the analyzer, tests or results. The [sampling plan](../benchmarks/label-design.md) assigns labels to specific changes before the archives exist. It includes 1,370 distinct decidable cases after ignoring names, locales and density. |
| 60 | Supplemental synthetic AABs | [Explicit module scenarios](../benchmarks/modules.mjs) cover installation, conditional delivery, on-demand features, moves between modules and verification on three ABIs. These are archive-only checks. |
| 15 | Four source-built Android bundles | An independently written [Java reference](../benchmarks/Reference.java) calls the pinned bundletool API, lists actual selected APKs, inspects ZIP entries and measures the download range. There are four native comparisons, four rebuilds, six size checks and one missing-Java control. |
| 1 | LocalSend 1.17.0 ARM64 | The original release is compared with itself. The reference reads the native entries independently. |
| 3 | Modified LocalSend copies | The reference deletes the AOT library, the engine, or both and checks the remaining path set. The ZIP copies have invalid signatures and are used only for static analysis. |

The [label generator](../benchmarks/labels.mjs) and [real case builder](../benchmarks/real.mjs) do not run RelDoc. The [fixture encoder](../benchmarks/fixtures.mjs) sees only input facts. The [output reader](../benchmarks/observe.mjs) receives no expected decisions or blocker keys. The [scorer](../benchmarks/score.mjs) joins predictions to the frozen labels by ID and position. To generate a candidate label file without executing RelDoc, run `node benchmarks/freeze.mjs` after provisioning. It writes only `target/benchmark/labels.jsonl`. Review new labels and version future corpora separately.

## What the scores mean

- A positive decision is a release-blocking failure, exit 1. A negative decision is a complete pass, exit 0. A known loss of SDK or ABI support blocks release. Two builds known to be incompatible with the same device can pass that comparison. Check the support rows before drawing a coverage conclusion.
- The **clean baseline** subset uses the frozen build facts and policy to select supported, compliant baselines. It measures newly introduced blockers. The full decision set also checks pre-existing required gaps and already unsupported profiles.
- Precision divides true positives by all predicted positives. Recall divides true positives by all labelled positives. Accuracy divides correct decisions by all decidable cases. Coverage divides completed decisions by decidable cases. An unexpected exit 2 reduces accuracy and coverage and counts as a miss on a positive. An undefined rate is `null` in JSON.
- Expected incomplete or invalid inputs have their own class. Each must return 2. A malformed input must yield a diagnostic and no report. A valid incomplete analysis must preserve known findings. Neither is counted as a clean negative. Each matrix has expected rows and observed columns in exit order 0, 1, 2.
- Finding precision and recall pool blocking keys across cases and stages, including known blockers in incomplete runs. Each key includes the rule and, for libraries, the module and full ABI-specific path. The reader also checks the device profile. Optional losses count only with warnings promoted. A correct exit with the wrong path creates a miss and an extra finding.
- The full gate requires at least 99% precision and recall for decisions and findings, including the clean baseline subset. It requires at least 1,000 independently specified decidable APK cases, real builds, complete decision coverage, all expected incomplete outcomes and no evidence validation errors. Every mandatory missing path must be detected at the right stage and its case must have the right exit. The CI job fails if a gate fails.

## Limits

The independently specified labels use programmatic expansion. Cases share construction patterns, builds and policies. No human panel reviewed each case, and the projects were selected deliberately. The sample app and one public Flutter release provide narrow real-world coverage. The reference and RelDoc share bundletool, so agreement tests integration with that tool and cannot establish its correctness. The two ARM64 profiles exercise different locales on the same architecture.

The benchmark covers packaging and delivery blockers. It does not evaluate runtime loading, regressions outside the supplied policies, Play Store behavior, ownership accuracy, translation quality, diagnostic wording or every verification change label. The [A–L integration tests](verification.md#acceptance-evidence) cover additional contracts including CLI and MCP parity. A perfect finite result cannot establish future field performance or rule out every way an input can be incomplete.
