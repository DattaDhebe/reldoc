# RelDoc benchmark v2

**The v2 score gates passed.**

The analyzer matched the exit, blocking findings and verification states in **123 of 123 cases**. Each comparison or three-build verification contributes one case.

## Case mix

The table groups cases by baseline, origin, split and project. Groups overlap. Modified copies share their upstream release pair. Generated fixtures count toward cases and profiles only. The clean subset uses the frozen baseline labels.

| Group | Projects | Release pairs | Profiles | Cases | Expected pass | Expected block | Expected incomplete |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All cases | 7 | 14 | 5 | 123 | 105 | 17 | 1 |
| Clean baseline | 7 | 14 | 5 | 80 | 66 | 14 | 0 |
| Upstream | 7 | 14 | 5 | 107 | 101 | 6 | 0 |
| Modified | 2 | 2 | 1 | 8 | 2 | 6 | 0 |
| Generated | 0 | 0 | 2 | 8 | 2 | 5 | 1 |
| Development | 5 | 10 | 5 | 88 | 74 | 13 | 1 |
| Held out | 2 | 4 | 5 | 35 | 31 | 4 | 0 |
| Project anxreader | 1 | 2 | 5 | 20 | 16 | 4 | 0 |
| Project calculator | 1 | 2 | 5 | 15 | 15 | 0 | 0 |
| Project florisboard | 1 | 2 | 5 | 15 | 15 | 0 | 0 |
| Project jellyfin | 1 | 2 | 5 | 15 | 15 | 0 | 0 |
| Project neostore | 1 | 2 | 5 | 15 | 13 | 2 | 0 |
| Project newpipe | 1 | 2 | 5 | 15 | 13 | 2 | 0 |
| Project obtainium | 1 | 2 | 5 | 20 | 16 | 4 | 0 |

## Release decisions

Exit 1 is positive and exit 0 is negative. Precision divides true positives by predicted blocks. Recall divides true positives by expected blocks. An em dash means the denominator is zero.

Coverage divides completed decisions by decidable cases. Accuracy uses the same denominator. An unexpected exit 2 or invalid prediction reduces coverage and accuracy and counts as a miss on an expected block.

| Group | Decided / decidable | Coverage | TP | FP | FN | Precision | Recall | TN | Accuracy |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All cases | 122 / 122 | 100% | 17 | 0 | 0 | 100% | 100% | 105 | 100% |
| Clean baseline | 80 / 80 | 100% | 14 | 0 | 0 | 100% | 100% | 66 | 100% |
| Upstream | 107 / 107 | 100% | 6 | 0 | 0 | 100% | 100% | 101 | 100% |
| Modified | 8 / 8 | 100% | 6 | 0 | 0 | 100% | 100% | 2 | 100% |
| Generated | 7 / 7 | 100% | 5 | 0 | 0 | 100% | 100% | 2 | 100% |
| Development | 87 / 87 | 100% | 13 | 0 | 0 | 100% | 100% | 74 | 100% |
| Held out | 35 / 35 | 100% | 4 | 0 | 0 | 100% | 100% | 31 | 100% |
| Project anxreader | 20 / 20 | 100% | 4 | 0 | 0 | 100% | 100% | 16 | 100% |
| Project calculator | 15 / 15 | 100% | 0 | 0 | 0 | — | — | 15 | 100% |
| Project florisboard | 15 / 15 | 100% | 0 | 0 | 0 | — | — | 15 | 100% |
| Project jellyfin | 15 / 15 | 100% | 0 | 0 | 0 | — | — | 15 | 100% |
| Project neostore | 15 / 15 | 100% | 2 | 0 | 0 | 100% | 100% | 13 | 100% |
| Project newpipe | 15 / 15 | 100% | 2 | 0 | 0 | 100% | 100% | 13 | 100% |
| Project obtainium | 20 / 20 | 100% | 4 | 0 | 0 | 100% | 100% | 16 | 100% |

## Blocking findings and mandatory paths

Both stages count, including known blockers on incomplete runs. A match requires the same stage, rule, profile, module and exact path including ABI. Path columns show detected / expected. A mandatory case needs every required path and the correct exit.

| Group | TP | FP | FN | Precision | Recall | Candidate paths | Fix paths | Mandatory cases |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| All cases | 28 | 0 | 0 | 100% | 100% | 12 / 12 | 6 / 6 | 13 / 13 |
| Clean baseline | 25 | 0 | 0 | 100% | 100% | 12 / 12 | 6 / 6 | 13 / 13 |
| Upstream | 8 | 0 | 0 | 100% | 100% | 0 / 0 | 0 / 0 | 0 / 0 |
| Modified | 12 | 0 | 0 | 100% | 100% | 8 / 8 | 4 / 4 | 8 / 8 |
| Generated | 8 | 0 | 0 | 100% | 100% | 4 / 4 | 2 / 2 | 5 / 5 |
| Development | 21 | 0 | 0 | 100% | 100% | 8 / 8 | 4 / 4 | 9 / 9 |
| Held out | 7 | 0 | 0 | 100% | 100% | 4 / 4 | 2 / 2 | 4 / 4 |
| Project anxreader | 7 | 0 | 0 | 100% | 100% | 4 / 4 | 2 / 2 | 4 / 4 |
| Project calculator | 0 | 0 | 0 | — | — | 0 / 0 | 0 / 0 | 0 / 0 |
| Project florisboard | 0 | 0 | 0 | — | — | 0 / 0 | 0 / 0 | 0 / 0 |
| Project jellyfin | 0 | 0 | 0 | — | — | 0 / 0 | 0 / 0 | 0 / 0 |
| Project neostore | 3 | 0 | 0 | 100% | 100% | 0 / 0 | 0 / 0 | 0 / 0 |
| Project newpipe | 3 | 0 | 0 | 100% | 100% | 0 / 0 | 0 / 0 | 0 / 0 |
| Project obtainium | 7 | 0 | 0 | 100% | 100% | 4 / 4 | 2 / 2 | 4 / 4 |

## Incomplete outcomes and evidence

Expected incomplete cases stay outside the binary decision scores. Recognized cases have a valid exit 2. An unsafe pass is a reported exit 0 on an expected incomplete case, even if the report was invalid. Missing predictions count as invalid.

| Group | Expected | Reported | Recognized | Unsafe passes | Invalid predictions | Cases with mismatches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| All cases | 1 | 1 | 1 | 0 | 0 | 0 |
| Clean baseline | 0 | 0 | 0 | 0 | 0 | 0 |
| Upstream | 0 | 0 | 0 | 0 | 0 | 0 |
| Modified | 0 | 0 | 0 | 0 | 0 | 0 |
| Generated | 1 | 1 | 1 | 0 | 0 | 0 |
| Development | 1 | 1 | 1 | 0 | 0 | 0 |
| Held out | 0 | 0 | 0 | 0 | 0 | 0 |
| Project anxreader | 0 | 0 | 0 | 0 | 0 | 0 |
| Project calculator | 0 | 0 | 0 | 0 | 0 | 0 |
| Project florisboard | 0 | 0 | 0 | 0 | 0 | 0 |
| Project jellyfin | 0 | 0 | 0 | 0 | 0 | 0 |
| Project neostore | 0 | 0 | 0 | 0 | 0 | 0 |
| Project newpipe | 0 | 0 | 0 | 0 | 0 | 0 |
| Project obtainium | 0 | 0 | 0 | 0 | 0 | 0 |

## Verification changes

Each cell shows matched / reported / expected changes. A match requires the correct state on the same finding. Swapping two states can leave totals unchanged while losing both matches.

| Group | All changes | Resolved | Persistent | Newly introduced | Unverified |
| --- | ---: | ---: | ---: | ---: | ---: |
| All cases | 15 / 15 / 15 | 5 / 5 / 5 | 5 / 5 / 5 | 4 / 4 / 4 | 1 / 1 / 1 |
| Clean baseline | 15 / 15 / 15 | 5 / 5 / 5 | 5 / 5 / 5 | 4 / 4 / 4 | 1 / 1 / 1 |
| Upstream | 2 / 2 / 2 | 0 / 0 / 0 | 2 / 2 / 2 | 0 / 0 / 0 | 0 / 0 / 0 |
| Modified | 8 / 8 / 8 | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 | 0 / 0 / 0 |
| Generated | 5 / 5 / 5 | 1 / 1 / 1 | 1 / 1 / 1 | 2 / 2 / 2 | 1 / 1 / 1 |
| Development | 11 / 11 / 11 | 3 / 3 / 3 | 4 / 4 / 4 | 3 / 3 / 3 | 1 / 1 / 1 |
| Held out | 4 / 4 / 4 | 2 / 2 / 2 | 1 / 1 / 1 | 1 / 1 / 1 | 0 / 0 / 0 |
| Project anxreader | 4 / 4 / 4 | 2 / 2 / 2 | 1 / 1 / 1 | 1 / 1 / 1 | 0 / 0 / 0 |
| Project calculator | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| Project florisboard | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| Project jellyfin | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |
| Project neostore | 1 / 1 / 1 | 0 / 0 / 0 | 1 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 |
| Project newpipe | 1 / 1 / 1 | 0 / 0 / 0 | 1 / 1 / 1 | 0 / 0 / 0 | 0 / 0 / 0 |
| Project obtainium | 4 / 4 / 4 | 2 / 2 / 2 | 1 / 1 / 1 | 1 / 1 / 1 | 0 / 0 / 0 |

## Limits

The results apply to the selected APKs, policies and profiles. Several cases reuse the same builds. Modified copies and generated fixtures test controlled changes and cannot estimate how often regressions occur upstream. Static checks cannot establish runtime behavior, actual store delivery or market coverage.
