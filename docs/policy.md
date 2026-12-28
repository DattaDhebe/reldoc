# Define a release policy

Start with [the sample policy](../examples/android/policy.json). Compare the same application, artifact kind and declared build variant. RelDoc uses the same policy and profiles when it compares a rebuild with the baseline.

## Version 1

```json
{
  "schema_version": 1,
  "libraries": [
    {"module": "base", "name": "libvoice.so", "abis": ["arm64-v8a", "armeabi-v7a"], "required": true},
    {"module": "base", "name": "libvoice.so", "abis": ["x86_64"], "required": false},
    {"module": "camera", "name": "libcamera.so", "abis": ["arm64-v8a"], "required": true}
  ],
  "flutter": false,
  "max_download_growth_bytes": 524288,
  "deny_warnings": false
}
```

This example requires matched device delivery estimates. For a standalone APK or a bundle archive comparison, remove the budget or set it to `null`. Omit the camera rule for apps without that feature.

| Option | Default | Behavior |
| --- | --- | --- |
| `schema_version` | Required in a policy file | Must equal the integer 1 |
| `required_profiles` | Empty list | Require support for up to 64 distinct device names, matched exactly by filename stem |
| `libraries` | Empty list | Up to 128 explicit rules. Each needs a module, a single .so filename and a boolean `required` |
| `abis` | All selected ABIs | Up to 16 distinct ABI names per rule. Omitted and empty mean all. Rules for the same module and file must have disjoint scopes |
| `flutter` | false | Require both `libflutter.so` and `libapp.so` in base for every applicable ABI. `--flutter` also enables this release preset |
| `max_download_growth_bytes` | null | Optional integer from zero through 9,223,372,036,854,775,807 bytes per supported device. Zero disallows growth |
| `deny_warnings` | false | This or `--deny-warnings` makes a warning fail the run |

Unknown fields, invalid names, overlapping rules and conflicting Flutter overrides are errors. Module and library names use ASCII letters, digits, dots, underscores, plus signs or hyphens, at most 128 bytes. Use `base` for standalone APKs. Use separate rules without the Flutter preset for custom engine placement or ABI exceptions. A debug Flutter build may intentionally lack release AOT code. A Java-only app needs no native policy. Omitting the policy still checks comparability, support and sizes.

## Require device support

RelDoc v0.2 reads existing v1 policies unchanged. Upgrade the CLI and MCP server **before** enabling the optional field. Older analyzers reject unknown fields. To require two devices, add the following setting to a v1 policy, preserving any library and budget rules. This minimal example works on its own.

```json
{
  "schema_version": 1,
  "required_profiles": ["armv7-es", "arm64-ar"]
}
```

Supply `--devices examples/devices` on both `compare` and `verify`, or set `devices` on the MCP call. Keep the profile files with the policy in source control. Each name is the case-sensitive filename without the final `.json`. Use 1–256 UTF-8 bytes, no blank names, path separators, colons, control characters, directional formatting marks, `.` or `..`. Match the spelling exactly, including Unicode. Other supplied devices still get the regular regression checks.

Missing, unreadable or malformed required profiles produce a named `EVIDENCE_MISSING` finding and exit 2. Correct the JSON, permissions or filename and repeat the same comparison. Omitting `--devices` cannot satisfy a required name, even if it matches an archive ABI. Valid peers can still produce confirmed blockers. Invalid policies, unsafe MCP paths or resource limit violations can stop analysis before a report exists.

## Profiles and findings

Use `--devices` with one UTF-8 JSON file or a directory of up to 64 JSON files. A filename stem identifies a profile. Keep these files in their own directory. Use each [example](../examples/devices) as a template. Supply 1–16 ordered `supportedAbis`, 1–64 ordered `supportedLocales` using BCP 47 tags, positive integer `screenDensity` up to 10,000 and `sdkVersion` up to 1,000. RelDoc preserves subtag spelling and order, checks basic syntax and does not consult a language registry. A profile expresses a team support target. The sample profiles make no claims about market coverage.

Without profiles, the engine checks the archive per ABI and labels synthetic rows `archive_only`. An archive without native code or named ABIs uses the label `any`. No download estimate is produced. For an APK with profiles, RelDoc checks minimum SDK and ABI compatibility against the standalone file. For an AAB with profiles, the [delivery procedure](android.md) must succeed. The engine checks the first compatible ABI in device preference order. It records supported, unsupported and unknown results separately. When both builds exclude a device, the unsupported row is visible and only fails the check if the profile is required.

| Stable rule | Result |
| --- | --- |
| `SUPPORT_LOST` | A previously supported profile fails SDK or architecture constraints. No missing-file finding is inferred for that unsupported profile |
| `PROFILE_UNSUPPORTED` | Both builds exclude a required profile. Inspect the SDK or ABI reason. A newly lost device gets only `SUPPORT_LOST` for that loss |
| `NATIVE_MISSING` | A required path is absent from the applicable archive or selected set. Even a pre-existing absence violates the requirement |
| `NATIVE_OPTIONAL` | A formerly present optional file is gone. This emits a warning |
| `DOWNLOAD_GROWTH` | The new maximum estimated download minus the baseline maximum is strictly greater than the budget. Equality passes |
| `EVIDENCE_MISSING` | A mandatory profile or requested selection, size or module evidence is incomplete. Conditional and on-demand delivery stays unknown |

An optional rule still requests a check. A confirmed optional removal produces a warning. Unknown delivery of that library makes the comparison incomplete, even with warnings allowed. Modules outside the requested rules do not need a delivery verdict. Only install-time native libraries constrain which ABI the initial install can use.

RelDoc validates the bundle and APK set even when the manifest rules out the device. Failure to stage or build the set takes precedence over a known incompatibility. An unsupported profile on a valid set requires no size estimate.

Each finding includes observations, evidence, a next step and a runtime or measurement check. For example, repeat audio playback on the affected ABI after restoring a voice library. Package contents alone cannot show that a library loads successfully, that symbols match or that the app has access to audio devices.

## Verdict and verification

| Code | Status | CI behavior |
| --- | --- | --- |
| 0 | pass | Requested checks completed without a blocker |
| 1 | fail | A confirmed blocker remains, including warnings if promoted |
| 2 | incomplete or invalid | Check input errors on stderr. For an incomplete report, keep the known failures and inspect `errors` before retrying |

An incomplete run takes precedence over a policy failure. Incomparable inputs stop analysis. No report should be interpreted as a pass when parsing failed. In verification, `comparison` describes the failing build and `verification.comparison` describes the rebuild against the same baseline. `verification.changes` matches findings by rule, profile, module and path, which includes the ABI for libraries. A fix may be `resolved`, `persistent`, `newly_introduced` or `unverified`. Dropping support for the affected profile cannot count as restoring a file. An unrelated new blocker fails verification even when the original finding is resolved.

Both comparisons must have complete evidence. A rebuild that selects a different ABI can leave an earlier missing file unverified, even for an optional rule. This returns 2 unless the profile has a confirmed `SUPPORT_LOST` blocker, which returns 1 when the rest of the evidence is complete.

When the original library cannot be checked because the selected ABI changed, `verification.comparison.errors` identifies the original path and the selected ABI. MCP exposes that reason through `first_error` when it is the first evidence gap. If only the candidate supported the device, `SUPPORT_LOST` preserves the actual baseline status and identifies the candidate's ABI in the evidence.

For a short review use `--format summary`. The blocker count includes promoted warnings, which also appear in the warning count. The summary prioritizes current blockers, evidence gaps and unverified items before nonblocking warnings and resolved items. It displays at most eight details. The complete reports and exit codes are unaffected by this display limit. A profile can be SDK- and ABI-compatible yet still lack a required library.

## Machine contracts

The [versioned schemas](../schemas/v1) are generated from Rust types. Use `reldoc schema policy`, `device`, `ownership`, `inspect`, `doctor` or `report` to read one. `reldoc schema mcp` lists the same eight input and output schemas as MCP discovery. Semantic checks such as overlapping ABI scopes also run in the engine. Configurations and ownership maps are limited to 1 MiB each, device profiles to 64 KiB each. Use UTF-8 JSON, including on Windows. RelDoc accepts a UTF-8 BOM.

The [ownership guide](ownership.md) covers Gradle attribution and Flutter package evidence. The [archive guide](archive.md) explains category accounting, supported Android manifest fields and ZIP bounds.
