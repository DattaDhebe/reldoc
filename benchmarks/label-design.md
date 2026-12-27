# How the synthetic cases are labelled

[The label generator](labels.mjs) is a deterministic set of test plans. Its author used
the [MVP acceptance criteria](../docs/MVP.md) and the [policy contract](../docs/policy.md)
without reading RelDoc source, tests, existing fixtures, reports or run logs, or
executing RelDoc. The runner supplies the archive encoding and the analyzer under
test. The generator imports neither. It needs no random seed, system clock or files.

Each plan assigns the expected consequences of a change before materializing the
builds. For example, in `preference` the plan names the target ABI slot and lists
the expected missing files for four policy scopes. The input builder puts the
chosen files in that slot. The label builder formats those preassigned losses
as finding keys. It never searches a ZIP or runs a second implementation of ABI
selection. In `repair` the starting point is a set of intended finding lifetimes.
A persistent file gap withholds a file from both later builds. A new gap withholds
it only from the last build. This gives a reviewer both the expected findings and
the reason for each one.

To inspect the labels before evaluating anything, run this from the repository
root with Node.js 24. The output is one JSON object per line.

```sh
node --input-type=module -e "import {syntheticCases} from './benchmarks/labels.mjs'; for (const row of syntheticCases()) console.log(JSON.stringify(row))"
```

## Sampling plan

A case is one comparison or one three-build verification for one explicit device.
The table counts expected **final** decisions. Each verification also has a
separately labelled failing middle build. Counting findings or both verification
stages as extra cases would inflate the sample size.

| Family | Design | Pass | Fail | Incomplete or invalid |
| --- | --- | ---: | ---: | ---: |
| `scopes` | 4 ABI orders × 4 required-file histories × 5 optional-file histories × 4 unrelated removals or controls | 128 | 192 | 0 |
| `flutter` | 4 orders × 4 histories each for AOT and engine × 4 policy modes | 144 | 112 | 0 |
| `preference` | 4 orders × 4 transitions in preferred ABI availability × 4 path changes × 4 scopes | 144 | 112 | 0 |
| `sdk` | 3 device SDKs × 9 transitions across the minimum SDK boundary × 6 native or Java-only fixtures | 72 | 90 | 0 |
| `architecture` | 4 orders × 9 transitions between preferred, fallback and incompatible builds × 2 file states | 32 | 40 | 0 |
| `repair` | 4 orders × 56 assignments of clean, resolved, persistent or new gaps to three paths, with a failing middle build | 28 | 196 | 0 |
| `coverage` | 4 orders × 4 original failures × 5 proposed fixes, including SDK or ABI loss | 32 | 48 | 0 |
| `budget` | 4 orders × 6 file sets × 4 policies with a requested download estimate | 0 | 0 | 96 |
| `invalid` | 10 different faults applied to the same comparison | 0 | 0 | 10 |
| **Total** | **1,476 cases** | **580** | **790** | **106** |

The 1,370 decidable cases include 1,066 comparisons and 304 verifications.
They differ in build contents, minimum SDKs, policy, ordered device ABIs or device
SDK, even after removing identifiers, package names, locale and density. The
device orders exercise both directions of the ARM and x86 ABI pairs. The
32-bit-first orders are synthetic preference tests. They make no claim about
commercial device configurations. A neutral native file keeps an ABI present
when an experiment removes the last library of interest. Dedicated support
cases remove the architecture itself.

## What counts as a blocker

- The policy applies to the first compatible ABI. Missing required paths count
  even if absent in the baseline. An optional loss blocks only when promoted.
  Absence from both builds never counts as a newly lost optional path.
- Minimum SDK equality is supported. Losing support produces `SUPPORT_LOST`
  and suppresses guesses about missing files. An already unsupported profile
  that stays unsupported is a negative control.
- A verification compares both later builds with the same baseline. The
  `initial` and `blockers` arrays give the exact blocking sets for each stage.
  For example, a rebuild that drops the affected ABI without a fallback fails
  with `SUPPORT_LOST`. It supplies no evidence of file restoration. The arrays
  describe blocking findings, so they do not encode the text of the change
  explanation or a separate lifecycle field.
- A standalone APK cannot establish compliance with a requested device
  download budget. All 96 such cases require exit 2. Of these, 48 also have
  known blockers, totalling 48 required gaps and 8 promoted optional losses.
  The 10 input faults require rejection before a valid comparison. Neither
  group is a clean negative for binary release classification.

The cases are synthetic, independently specified and mechanically expanded.
They share design factors and are statistically dependent. Results measure
the tested combinations. They cannot estimate real release prevalence, prove
runtime loading or quantify performance on untested projects. The synthetic
plans cover standalone APK policy decisions. Actual bundle selection and
measured download growth need separate delivery evidence.
