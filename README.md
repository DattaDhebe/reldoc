# RelDoc

**Which devices could lose a working feature after this update?**

RelDoc (Release Doctor) is a planned local command-line tool and Model Context Protocol (MCP) server for Android and Flutter teams. Give it a known-good build, a release candidate and the device profiles you support. It will compare what each profile receives, show the evidence behind each change and check the next build for the same problem.

**Status** · Design and test specification. This repository contains the [MVP requirements](docs/MVP.md) and [sample device profiles](examples/devices). There is no installable release yet.

## A release review in three builds

Imagine an audio app whose playback feature requires `libvoice.so`. The library is inside the new bundle, but only for one processor architecture. A whole-bundle file search would miss the problem.

| Example device | Baseline | Candidate | Rebuilt fix |
| --- | --- | --- | --- |
| ARM64, English and French | Present | Present | Present |
| ARMv7, Spanish | Present | **Missing** | Present |
| x86-64, Japanese | Present | Present | Present |

This is an illustrative result. A useful report should identify the affected device, name the missing file in the selected APK set, show any evidence tying it to a dependency, and suggest a playback test. Restoring the file resolves the packaging issue. Playback still needs a runtime test.

## Planned workflow

- **Local CLI** for comparing APKs and Android App Bundles, inspecting native libraries and checking size budgets in CI.
- **MCP over standard input and output** for asking a coding assistant what changed, what to test and whether a rebuild fixed it.
- **One set of findings** for text, JSON and Markdown reports. Missing evidence stays visible.
- **Offline analysis** with no account, API key, cloud upload or connected phone required. Device-specific bundle checks use a local copy of [Google bundletool](https://developer.android.com/tools/bundletool).

## Explore the design

The [acceptance tests](docs/MVP.md#acceptance-tests) define the first release. The [device profiles](examples/devices) are synthetic inputs for repeatable checks. They make no claims about market coverage.

Contributions are welcome. For a packaging issue, share a small synthetic reproduction, expected result and tool versions. Keep app builds, signing material, private logs and user data out of public issues.

[MIT license](LICENSE)
