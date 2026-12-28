# RelDoc improvement roadmap

**Product goal** — Before shipping an Android or Flutter update, a team can identify affected devices, understand the evidence, block an unsafe release and verify the repair using its own builds.

The [v0.2 verification record](v0.2.md) covers the first milestone. The [v0.3 benchmark](benchmark-v2.md) covers seven additional projects. The [v0.4 verification record](v0.4.md) tracks language coverage. The [v0.5 measurements](performance.md) cover scaling to 64 devices. The next proposed milestone is v1.0, with no release date. Use the [Codex prompts](../RelDoc-Codex-Goal.md) to work on one milestone at a time.

## Current release workflow

Start with the [v0.5.0 release notes](releases/0.5.0.md), [installation and upgrade steps](../README.md#download-a-native-build) or [interactive announcement](https://dattadhebe.github.io/reldoc/releases/0.5.0/). The Rust CLI and [eight MCP tools](mcp.md) compare APKs and AABs and verify a third build against the original baseline. The [demo](https://dattadhebe.github.io/reldoc/) and [challenge](https://dattadhebe.github.io/reldoc/challenge/) present recorded results in English, Spanish and Arabic.

An existing policy can pass when both builds already exclude a device. In v0.2, teams can [require device support](policy.md#require-device-support) to close this gap. The [v1 benchmark](benchmark.md) has 1,536 synthetic cases, 16 cases using real builds and three modified Flutter copies. The [v2 results](../benchmarks/v2/report.md) keep public APKs, modified copies and generated controls separate.

## v0.2 · Make the first release check dependable

**User story** — A team chooses the devices it promises to support, checks a candidate in CI and knows whether to repair the build or the check itself.

| Case | Deliverable | Acceptance evidence |
| --- | --- | --- |
| M | Add `reldoc init` for a chosen output directory. Provide Android and Flutter starting policies and editable device examples. | Run in a new directory with spaces and mixed scripts. Validate every generated file with the real engine. Repeat without overwriting existing files. Explain which settings are examples and require review. |
| N | Add `reldoc doctor` with an explicit choice of standalone APK or device-targeted AAB checks. Report each prerequisite and a corrective action in text and versioned JSON. | An APK setup passes without Java. A device-targeted AAB setup returns 2 for missing Java, an incompatible tool, an unexpected JAR digest or an unusable temporary directory. Provisioned tools pass. No downloads or changes to project inputs occur. A setup result makes no release verdict. |
| O | Let teams require support for named device profiles through an opt-in policy. Preserve existing defaults and old policy files. | Exercise every row of the coverage table below with the CLI and a real MCP client. Identify the affected profile and distinguish incompatibility from unavailable evidence. Validate schema compatibility and provide a migration example if a new schema version is needed. |
| P | Provide a reusable GitHub Actions example with read-only repository permissions, pinned tools and a concise Markdown summary. | Run the real CLI on a clean candidate, a missing library, a restored build, an unrelated new blocker and an incomplete run. Save the original numeric exit in the summary. Fail the job on 1 or 2 even when rendering succeeds. Show affected profiles, evidence and a verification command. Keep binaries, private paths and signing data out of the summary. |
| Q | Document test signing and security reporting in `SECURITY.md`. Link the [existing fixture explanation](android.md) and distinguish the public test fixture from production credentials. | Check the fixture digest before use, exercise an unexpected digest and demonstrate that examples never request production keys. Document how to confirm a scanner match without disclosing its value. Keep scanning enabled. No automatic dismissals or broad exclusions. |

### Required device coverage

Use the same baseline, device files and policy for comparison and verification. Assume the named profile is mandatory and no other check fails unless indicated.

| Situation | Expected result |
| --- | --- |
| The candidate supports the required device and all checks complete | 0 |
| Both builds exclude a named mandatory device | 1 with evidence of the known incompatibility |
| Both builds exclude that device and the new rule is disabled | Existing behavior stays unchanged, including a visible unsupported row |
| The candidate drops support that the baseline provided | 1 with `SUPPORT_LOST`, without a duplicate blocker for the same loss |
| A required profile is absent, unreadable or lacks delivery evidence | 2 with remediation, never a pass |
| A confirmed missing file on one device and unavailable selection on another | 2 with the confirmed missing path retained |
| A rebuild drops the affected device instead of restoring the library | 1 for confirmed support loss, or 2 when evidence is unavailable. The original finding stays unverified |

**First-use test** — From a provisioned clean checkout, follow only the English or Spanish quick start. Generate a configuration, check prerequisites, reproduce the ARMv7 failure and verify its fix. Record the commands, elapsed time and any intervention. Target five minutes after provisioning. Keep the offline demo distinct from genuine device delivery.

## v0.3 · Measure reliability on unfamiliar apps

**User story** — A team can judge whether the published results are relevant to its own release process.

See the [release evidence](verification.md#release-030) and [reproduction instructions](benchmark-v2.md#reproduce). The [publication checklist](releases/README.md) covers packaging and verifying the native downloads.

- Build a separately versioned corpus covering at least six independently maintained Android projects including two Flutter apps. Use two genuine versions per project. Reserve at least two whole projects, including a Flutter project, for evaluation after implementation. Record provenance, licenses, hashes and reproduction instructions. Keep private and nonredistributable builds out of Git.
- Have a reviewer independent of the analyzer label expected outcomes before predictions. Freeze the cases and explain disputed labels. Separate unchanged upstream releases, deliberately modified copies and generated fixtures. Count projects, release pairs, profiles and cases independently.
- Report false positives, false negatives, incomplete outcomes, decision coverage, exact missing paths and verification states by group. Include a clean-baseline subset. Report undefined rates when a group has no examples of a class. Document any tuning after seeing held-out results and reserve fresh projects for the next evaluation.
- Reproduce each real regression on the original pair and test the repair where a third build is available. Keep v1 results reproducible. Publish limitations beside the updated charts.

## v0.4 · Complete the international workflow

Human review is still open for [Spanish](reviews/es.md) and [Arabic](reviews/ar.md). Across three languages, [NVDA reported all 27 selected objects](screen-reader.md) on Windows and [Orca produced all 12 expected automatic announcements](screen-reader.md#linux-automatic-announcements) on Linux. Windows automatic speech, terminal use and human listening remain open.

**User story** — A reviewer can understand the whole release decision in their language and share the same machine evidence with colleagues.

- Complete English and Spanish setup, diagnostics and remediation. Add an Arabic catalog and right-to-left examples. Include the browser demo, challenge and keyboard navigation in the language review.
- Verify regional fallback and missing translations. Compare the same inputs across locales through CLI and MCP on Linux, Windows and macOS. Require identical IDs, numeric bytes, split selections, sort order and verdicts. Preserve technical filenames and ordered device locales.
- Test small screens, keyboard focus, screen-reader labels and mixed-direction names. Have a fluent reviewer check the release instructions before claiming reviewed language support. Label unreviewed translations clearly.

## v0.5 · Reduce repeated release review time

The [Windows comparison](performance.md) exceeded the 20% target. Median warm time for 16 profiles fell by 86.6% in the full study and 78.1% in the alternating check. Both versions produced identical reports for every measured case. See the [verification evidence](verification.md#version-050) for scope and outstanding checks.

The implementation reuses one Java process per build for multi-device selection with a full JDK 17. Inputs, commands, split extraction and size calculation remain separate for every device. Completed evidence survives a selector failure, unfinished profiles remain unknown and no results are shared between calls. [Try the four-device walkthrough](../README.md#compare-android-bundles).

**User story** — A team can review more device profiles and still understand where the time went.

- Establish repeatable cold and warm measurements for 1, 4, 16 and 64 profiles. Record wall time, peak memory, subprocess counts, machine details and raw samples. Separate archive-only time from bundletool delivery time.
- Profile first. Improve the slowest measured step. If reusing results, test changes to artifact contents, tool version, policy, device inputs and selection settings. A failed or cancelled operation must never supply a passing result.
- Target at least 20% lower median time on the preselected 16-profile AAB workflow on the same host. Require equivalent findings and coverage, including missing evidence. Report regressions and misses honestly. Refresh the [peer comparison](comparison.md) only for tasks actually run.

## v1.0 · Prepare a stable distribution

**User story** — A team can install a known version, upgrade safely and roll back if needed.

Document supported inputs, schema evolution, CLI exit codes, MCP compatibility and deprecation policy. Test upgrades from v0.1 policies and clients. Produce checksummed packages with matching sources, license notices and installation, removal and rollback instructions. Verify from fresh Windows, Linux and macOS environments. Publish a compatibility matrix, changelog and known limitations in the checkout. Obtain separate authorization for any public release, package registry or signing operation.

## Shared release criteria

1. Keep [MVP tests A–L](MVP.md#acceptance-tests), all eight MCP tools and existing machine contracts working. Verify fixes against the original baseline. Preserve local analysis, bounded resources, cancellation, input immutability and the MIT license. Never run inspected apps or their build scripts.
2. Use the [verification guide](verification.md), [benchmark protocol](benchmark.md) and [peer instructions](comparison.md). On a provisioned checkout run the commands below and any new milestone tests. Record versions, commit, platform and outcomes. Distinguish local checks from completed hosted jobs.
3. Require at least 99% precision and 99% recall for both decisions and blocking findings on supported cases, including the clean-baseline subset. Require 100% detection of mandatory missing paths at the correct stage, full decision coverage and zero incomplete passes. Keep at least 1,000 independently labelled decidable cases. Track new policy cases separately until their labels are frozen. Never change expected outcomes to match predictions.
4. Supply an evidence table for each acceptance case. Mark unavailable integrations as unverified and document the exact retry command. Keep unsupported runtime behavior, actual store delivery and market coverage outside static-analysis claims.

```sh
node scripts/verify.mjs
node --test scripts/demo.test.mjs scripts/windows-runtime.test.mjs benchmarks/score.test.mjs benchmarks/peers/validate.test.mjs
npm ci --prefix scripts/browser --ignore-scripts --no-audit --no-fund
npm test --prefix scripts/browser
node benchmarks/check.mjs
node --test benchmarks/performance/score.test.mjs
node benchmarks/performance/check.mjs
node benchmarks/peers/charts.mjs
node benchmarks/run.mjs
node --test "benchmarks/v2/*.test.mjs"
node benchmarks/v2/check.mjs
node benchmarks/v2/provision.mjs
node benchmarks/v2/run.mjs
```

The verification command needs the documented external inputs to exercise every integration. The audits read saved evidence. The v2 provision command retrieves public APKs. Both benchmark runners measure the current release binary. For a fresh peer comparison, provision the additional pinned tools and run `node benchmarks/peers/run.mjs`.
