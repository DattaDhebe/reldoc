import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const file = 'target/benchmark/summary.json'
const summary = JSON.parse(readFileSync(file, 'utf8'))
assert.equal(summary.schema, 1)
const pct = n => n === null ? '—' : (100 * n).toFixed(2) + '%'
const write = console.log
write('## RelDoc benchmark ' + (summary.passed ? 'passed' : 'failed'))
write()
write('| Scope | Cases | Decidable | Decided | TP | FP | FN | TN | Precision | Recall | Accuracy |')
write('| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |')
for (const [name, result] of [
  ['All', summary.all], ['Clean baseline', summary.regressions],
  ['Synthetic APK', summary.group.apk], ['Synthetic AAB', summary.group.modules],
  ['Real builds', summary.origin.real], ['Mutated release', summary.origin['mutated-real']]
]) {
  const { decision: d, cases } = result
  write('| ' + [name, cases, d.decidable, d.classified, d.tp, d.fp, d.fn, d.tn,
    pct(d.precision), pct(d.recall), pct(d.accuracy)].join(' | ') + ' |')
}
write()
const { mandatory: m, incomplete: i, findings: f, invalidEvidence } = summary.all
write('- Detected all required gaps with the correct exit in ' + m.detectedCases + ' of ' + m.cases + ' cases.')
write('- Located ' + m.detected + ' of ' + m.expected + ' mandatory missing paths across both stages.')
write('- Blocking findings reached ' + pct(f.precision) + ' precision and ' + pct(f.recall) + ' recall.')
write('- Recognized ' + i.recognized + ' of ' + i.expected + ' incomplete or invalid cases. ' + i.passed + ' passed.')
write('- Evidence checks flagged ' + invalidEvidence + ' cases.')
write()
write('The clean baseline row is a subset. An em dash marks an undefined rate. Shared fixtures limit generalization to other apps.')
write()
write('Labels SHA-256 ' + summary.labelsSha256)
write()
write('Predictions SHA-256 ' + summary.predictionsSha256)
if (!summary.passed) {
  write()
  write('Failed checks include ' + Object.keys(summary.gates).filter(k => !summary.gates[k]).join(', ') + '.')
}
