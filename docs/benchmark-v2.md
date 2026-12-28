# RelDoc v0.3 · Compatibility across public Android releases

This benchmark asks whether a team can identify a device that loses support, distinguish an existing exclusion from a new one and check a subsequent release against the original baseline. The [case-by-case data](../benchmarks/v2/predictions.jsonl), [results by group](../benchmarks/v2/report.md) and [independent review](../benchmarks/v2/REVIEW.md) are available without downloading apps.

## Results and limits

![Expected outcomes by group and observed precision and recall](../assets/benchmark-v2.svg)

All 122 decidable cases and the one incomplete case matched. There were 17 true blocks, 105 true passes, no false blocks and no missed blocks. All 28 blocking findings, 18 stage-specific missing paths and 15 verification changes matched. All 80 cases with a clean baseline matched. [Raw counts and undefined rates](../benchmarks/v2/summary.json) are available per group.

The first held-out run matched 35 of 35 cases, including 31 passes and four blocks. The only block on untouched held-out releases came from explicitly requiring x86-64 support for an ARM64 APK. The other three came from modified copies. Neither held-out project showed a new upstream support loss. All missing mandatory paths in this benchmark came from modified or generated APKs. No thresholds, labels, policies or analyzer behavior were tuned after seeing these results.

## Which devices lost support?

| APK series | Affected profile | First update | Third release against the original baseline |
| --- | --- | --- | --- |
| NewPipe 0.28.1 → 0.29.0 → 0.29.3 | ARM64, API 21 | Minimum SDK 21 → 23 | Still requires 23 |
| Neo Store 1.1.5 → 1.3.0 → 1.3.3 | ARM64, API 24 | Minimum SDK 24 → 26 | Still requires 26 |

These minimum SDK increases can be intentional. A team promising support for the older Android version would need to revisit its release policy. The third builds are subsequent releases. Their publishers made no claim here of a repair. Comparing only builds two and three misses both earlier changes.

The selected Flutter APKs target ARM64. Both exclude x86-64 before and after the update. A default comparison reports the device as unsupported without a new loss. Explicitly requiring that profile blocks both releases. Other APK variants for these apps may support different devices.

## Sample and independence

We chose public release assets with three distinct version codes in one package, consistent variants and published SHA-256 values. This is a convenience sample. [The catalog](../benchmarks/v2/sources.json) records each release URL, tag, exact size, hash, repository and license identifier as reported by GitHub. Check the original project at the corresponding tag for its license and notices. The repository contains no upstream APKs or modified app binaries.

| Source | Releases | APK variant | License identifier | Evaluation |
| --- | --- | --- | --- | --- |
| [Fossify Calculator](https://github.com/FossifyOrg/Calculator/releases) | 1.1.0, 1.3.0, 1.4.0 | FOSS | GPL-3.0 | Development |
| [NewPipe](https://github.com/TeamNewPipe/NewPipe/releases) | 0.28.1, 0.29.0, 0.29.3 | Main | GPL-3.0 | Development |
| [Jellyfin](https://github.com/jellyfin/jellyfin-android/releases) | 2.6.4, 2.7.0, 2.7.3 | Libre | GPL-2.0 | Development |
| [Neo Store](https://github.com/NeoApplications/Neo-Store/releases) | 1.1.5, 1.3.0, 1.3.3 | Main | GPL-3.0 | Development |
| [Anx Reader](https://github.com/Anxcye/anx-reader/releases) | 1.11.0, 1.12.0, 1.14.0 | Flutter ARM64 | MIT | Development |
| [FlorisBoard](https://github.com/florisboard/florisboard/releases) | 0.5.0, 0.5.1, 0.5.2 | Stable | Apache-2.0 | Held out |
| [Obtainium](https://github.com/ImranR98/Obtainium/releases) | 1.6.13, 1.7.0, 1.7.6 | Flutter ARM64 | GPL-3.0 | Held out |

The [freeze commit](https://github.com/DattaDhebe/reldoc/commit/9d84a1f9c264a829435fb2bc1172cb041715ccb5) precedes the first predictions. A separate AI reviewer used AAPT2 and JDK ZIP inventories to derive expected results without reading analyzer code or predictions. This shares a model family and written policy with the implementer. Human review is still open. The split is by entire project, including modified copies. The inputs and labels were visible during review. No output from a held-out project was used in development.

## Counting cases

- **107 upstream cases** use the unchanged public APKs. There are 21 releases, 14 adjacent release pairs and [five profiles](../benchmarks/v2/profiles.json). Each project contributes two comparisons and one three-build verification per profile. Two further comparisons opt into mandatory x86-64 support. Repeating the 72 comparisons in fresh processes adds no cases to the score.
- **Eight modified cases** check six local copies of Flutter APKs with a single ZIP entry removed. The first change removes `lib/arm64-v8a/libapp.so`. Follow-up checks cover restoration, the same omission and a different missing file, `lib/arm64-v8a/libflutter.so`. Altering a signed APK invalidates its signature. Never install these copies.
- **Eight generated cases** use inert data. They cover device requirements, a missing profile, loss of support during repair and path-level changes. The only incomplete example is generated.

A clean baseline supports the profile and contains all required files. The score counts a block as positive. It evaluates candidate and fix findings separately, including the rule, profile, module and exact path. The [scorer](../benchmarks/v2/score.mjs) also checks state changes and full decision coverage. A rate with no denominator is `null` in JSON and an em dash in tables. Several observations share the same releases. The sample provides no prevalence estimate, runtime test, store delivery measurement or estimate of market coverage. The [original benchmark](benchmark.md) remains separate and includes AAB delivery and a larger set of incomplete outcomes.

## Reproduce

Use Node 24.22.3 at the repository root for the offline audit. These commands read only saved evidence and test fixtures.

```sh
node --test "benchmarks/v2/*.test.mjs"
node benchmarks/v2/check.mjs
```

For a fresh measurement, follow the [build and Java setup](verification.md) with Rust 1.101.0, a JDK 17, `RELDOC_JAVA` and `RELDOC_BUNDLETOOL` pointing to the pinned tools. Use a writable temporary directory where AAPT2 can run. Ensure Git and curl are on PATH. Only the provision command fetches the APKs, about 330 MB. It checks the pinned size and SHA-256 for each file under `.reldoc/v2/apks`. A missing or changed upstream asset stops the run. Use a previously verified cached copy if needed. Keep these files local.

```sh
cargo build --release --locked
node benchmarks/v2/provision.mjs
node benchmarks/v2/run.mjs --development
node benchmarks/v2/run.mjs
```

The development command uses five upstream projects and the generated controls. The complete run checks the independent APK inventories again, requires the development gates to pass, then evaluates the other two projects. It verifies input hashes again at completion. See `target/benchmark-v2-dev` and `target/benchmark-v2`. The second directory contains predictions, repeat observations, the group summary, run metadata, Markdown and an SVG. Compare `predictions.jsonl` and `repeats.jsonl` there with the tracked files using `git diff --no-index`. Machine and executable metadata can differ between hosts.

To isolate a genuine change on a POSIX host, use the frozen inputs directly. No installation or signing is involved.

```sh
node --input-type=module -e "import {profiles} from './benchmarks/v2/corpus.mjs';import fs from 'node:fs';for(const n of ['arm64-api21','arm64-api24'])fs.writeFileSync('target/'+n+'.json',JSON.stringify(profiles[n]),{flag:'wx'})"
apk=.reldoc/v2/apks
target/release/reldoc compare "$apk/newpipe-1.apk" "$apk/newpipe-2.apk" --devices target/arm64-api21.json
target/release/reldoc verify "$apk/newpipe-1.apk" "$apk/newpipe-2.apk" "$apk/newpipe-3.apk" --devices target/arm64-api21.json
target/release/reldoc compare "$apk/neostore-1.apk" "$apk/neostore-2.apk" --devices target/arm64-api24.json
target/release/reldoc verify "$apk/neostore-1.apk" "$apk/neostore-2.apk" "$apk/neostore-3.apk" --devices target/arm64-api24.json
```

Run the four commands separately. Each should exit 1. The two verification commands should classify `SUPPORT_LOST` as `persistent`. In PowerShell, assign `$apk = '.reldoc/v2/apks'` and use `.\target\release\reldoc.exe` for the executable.

Use this frozen evaluation for regression testing from now on. Reserve AntennaPod and Ente Photos as candidates for the next independent evaluation. Their APKs were neither acquired nor evaluated for this benchmark. Confirm version availability, license information and project independence before including them.
