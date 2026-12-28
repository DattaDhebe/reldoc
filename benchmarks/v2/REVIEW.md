# Independent review of v2 expected outcomes

On 2026-12-28 a separate AI reviewer wrote [the reference procedure](reference.mjs) and checked the [frozen labels](labels.jsonl) before RelDoc predictions. The reviewer used the [policy](../../docs/policy.md), [MVP](../../docs/MVP.md) and [roadmap](../../docs/ROADMAP.md). The reviewer did not run RelDoc or read its analyzer source, predictions or v1 labels. The project agent supplied the APKs, case design, profiles and fixture construction. The reviewer shared the model family and policy with the project agent. Human review and independent replication remain open.

## Evidence checked

[Reference.java](Reference.java) verifies the bundletool SHA-256 before extracting AAPT2. AAPT2 2.19-9193536 reads package ID, version code and minimum SDK with `dump badging`. JDK 17 `ZipFile` reads the APK entry names. The reviewer used the paths under `lib/<abi>/` ending in `.so` to identify ABI coverage and check exact file requirements. The process runs no app or app build script. [Facts](facts.json) record all 33 APKs, including six modified copies and six generated fixtures.

The review checked package continuity, version order, minimum SDKs, ABI sets, the six native path differences, expected blockers and verification states by case family. The reviewer checked the case IDs against the labels and the recorded hashes of the review code, cases, profiles, facts and labels against [the freeze](freeze.json). The frozen label SHA-256 is `6b8b7e06845cb8165b5bbfe7698eb20da594f6b8aab93d04ed56f6c6a203f106`.

| Upstream project | Version codes in order | Minimum SDKs | Native coverage |
| --- | --- | --- | --- |
| Fossify Calculator | 7, 9, 10 | 26, 26, 26 | Four ABIs |
| NewPipe | 1006, 1014, 1017 | 21, 23, 23 | No native paths in 1006, then four ABIs |
| Jellyfin | 2060499, 2070099, 2070399 | 21, 21, 21 | Four ABIs |
| Neo Store | 1110, 1301, 1304 | 24, 26, 26 | Four ABIs |
| Anx Reader | 6306, 6313, 6321 | 24, 24, 24 | ARM64 only |
| FlorisBoard, held out | 115, 116, 117 | 26, 26, 26 | Four ABIs |
| Obtainium, held out | 23523, 23583, 33643 | 26, 26, 26 | ARM64 only |

Four ABIs means `arm64-v8a`, `armeabi-v7a`, `x86` and `x86_64`. The two Flutter projects have both `libapp.so` and `libflutter.so` on ARM64 in all upstream APKs.

## Decisions requiring interpretation

- NewPipe drops `arm64-api21` and Neo Store drops `arm64-api24` at the first update. Each third release keeps the higher minimum, so verification against the original baseline must report persistent `SUPPORT_LOST`. Comparing releases two and three on their own produces no further loss. These changes may be intentional.
- The Flutter APKs exclude `x86_64-ja` throughout. Only the two explicit required-profile checks block on that exclusion. Neither can establish a missing x86-64 library. Jellyfin's removed Cronet library also has no missing-file label because the policy never required it.
- Each modified copy has one fewer ARM64 library in its inventory. Restoring `libapp.so` resolves that path. Removing `libflutter.so` in the same rebuild creates a separate blocker. Repeating the original omission leaves it persistent.
- In `fixture-lost` the rebuild has only ARMv7 code. The ARM64 voice path remains unverified and confirmed support loss blocks release. In `fixture-absent` the required profile is unavailable, so evidence is incomplete. No blocker is inferred from that absence.

No unresolved label disputes remained at freeze. A clean baseline requires available profile evidence, SDK and ABI compatibility, and every required library on the selected ABI.

| Case origin | Expected pass | Expected fail | Expected incomplete | Clean baselines |
| --- | ---: | ---: | ---: | ---: |
| Upstream | 101 | 6 | 0 | 67 |
| Modified | 2 | 6 | 0 | 8 |
| Generated | 2 | 5 | 1 | 5 |

The 123 cases reuse releases, profiles and candidate findings across comparisons and verification. The two observed upstream support losses are in development projects. The held-out upstream cases contain no newly lost support or missing mandatory path. The labels cover standalone APK policy outcomes only. They cannot establish installability, runtime success, actual store delivery, market coverage or the app maintainers' support commitments.
