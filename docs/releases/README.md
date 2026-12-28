# Publishing a RelDoc version

The [workflow](../../.github/workflows/ci.yml) publishes GitHub Releases. Only an authorized push of a **new** `vX.Y.Z` tag can publish. A normal branch push, pull request or manual verification cannot create a release.

1. Choose a release version. Update `Cargo.toml` and `Cargo.lock` together and write `docs/releases/X.Y.Z.md`. Document compatibility, limitations, verification evidence and any required migration. Preserve the MIT license.
2. Follow the [verification guide](../verification.md) and the [benchmark procedure](../benchmark-v2.md). Check the original benchmark too. Never refresh frozen expected outcomes from predictions. Review the staged file list for private builds and local reports.
3. Commit the reviewed changes. From a clean checkout, run `node scripts/package.mjs` and inspect the local ZIP. Smoke-test the extracted CLI. Confirm that `git status --short` is empty and the proposed tag is unused on the remote.
4. After release authorization, push the reviewed commit on `main` and its matching tag. For a new version, `git tag vX.Y.Z HEAD` followed by `git push --atomic origin main refs/tags/vX.Y.Z` sends both together. Substitute the actual version. Leave published tags in place.
5. Follow the tag run under [Actions](https://github.com/DattaDhebe/reldoc/actions). The platform jobs verify the Cargo version, build each ZIP and run the extracted executable. The Android job tests genuine bundle delivery, Flutter, Gradle and both benchmarks. Linux predictions and repeats must match the reviewed v2 records.
6. Only the final publishing job gets permission to write repository contents. It checks the tag's commit, release notes and three expected filenames, generates `SHA256SUMS` and creates the release. Inspect [Releases](https://github.com/DattaDhebe/reldoc/releases), download each ZIP and compare the digest with the published file. Check the license, dependency notices, sources and version.
7. If an external service failed transiently, retry the failed job on the same tag after checking release state. If source changes are needed, prepare a new patch version. For local rollback, download the preceding verified release, extract it separately and point PATH and the MCP client back to its executable. Keep user policies and project files.

A checksum detects mismatched bytes. These archives carry no separate publisher signature. Build from the tagged source if your environment requires a locally approved toolchain.
