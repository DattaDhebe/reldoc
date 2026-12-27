import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { corpus, digest, label, readRows } from './corpus.mjs'
import { score } from './score.mjs'

// This is an offline audit of the published evidence. A fresh execution of
// the release CLI is a separate operation (run.mjs) and cannot update v1.
const dir = 'benchmarks/v1/'
const labels = readRows(dir + 'labels.jsonl')
const predictions = readRows(dir + 'predictions.jsonl')
const published = JSON.parse(readFileSync(dir + 'summary.json', 'utf8'))
const provenance = JSON.parse(readFileSync(dir + 'provenance.json', 'utf8'))
assert.equal(digest(readFileSync(dir + 'labels.jsonl')), published.labelsSha256)
assert.equal(digest(readFileSync(dir + 'predictions.jsonl')), published.predictionsSha256)
const synthesized = corpus().map(label)
assert.deepEqual(synthesized, labels.filter(row => row.origin === 'synthetic'))
assert.equal(labels.length, 1555)
for (const file of ['benchmarks/score.mjs', 'benchmarks/labels.mjs', 'benchmarks/modules.mjs',
  'benchmarks/fixtures.mjs', 'benchmarks/Reference.java', 'benchmarks/real.mjs']) {
  assert.equal(digest(readFileSync(file)), provenance.sources[file], file + ' changed since v1')
}
const result = score(labels, predictions)
assert.deepEqual(result, published)
assert(result.passed, 'Published result fails benchmark gates')
for (const [i, plan] of labels.entries()) {
  const { delivery, rejected } = predictions[i]
  assert.equal(!!rejected, plan.family === 'invalid')
  if (plan.group !== 'delivery' || plan.fault) continue
  for (const role of (plan.fix ? ['baseline', 'candidate', 'fix'] : ['baseline', 'candidate'])) {
    const expected = delivery.reference[role]
    const actual = delivery.measured[role]
    assert.match(delivery.hashes[role], /^[a-f0-9]{64}$/)
    assert.equal(actual.abi, plan.device.supportedAbis[0])
    if (expected.splits) {
      assert.deepEqual(actual.splits.toSorted(), Object.keys(expected.splits).sort())
      assert.deepEqual(actual.download, { min: expected.min, max: expected.max })
    }
    const paths = expected.libraries ?? Object.values(expected.splits).flat()
    const names = plan.policy.flutter ? ['libapp.so', 'libflutter.so'] : plan.policy.libraries.map(l => l.name)
    for (const name of names) {
      const path = 'lib/' + actual.abi + '/' + name
      assert.equal(actual.checked[path], paths.includes(path) ? 'present' : 'missing')
    }
  }
  const budget = plan.policy.max_download_growth_bytes
  if (typeof budget === 'string') {
    const delta = delivery.reference.candidate.max - delivery.reference.baseline.max
    assert(['delta', 'delta-1'].includes(budget))
    assert.equal(delivery.budget, budget === 'delta' ? delta : delta - 1)
  } else assert.equal(delivery.budget, budget ?? null)
}
console.log('Verified published predictions and references', result.predictionsSha256, result.all)
