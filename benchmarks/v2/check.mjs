// Audit saved, public observations without Java, app binaries or a network.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { audit, read, rows } from './freeze.mjs'
import { digest } from './provision.mjs'
import { json, lines, profiles } from './corpus.mjs'
import { score } from './score.mjs'
import { chart, report } from './report.mjs'

const { cases, labels, facts } = audit()
const predictions = rows('predictions.jsonl')
const repeats = rows('repeats.jsonl')
const metadata = JSON.parse(read('run.json'))
assert.match(metadata.source, /^[0-9a-f]{40}$/)
assert.match(metadata.binary, /^[0-9a-f]{64}$/)
assert.equal(metadata.freeze, digest(read('freeze.json')))
assert.equal(metadata.predictions, digest(read('predictions.jsonl')))
assert.equal(metadata.repeats, digest(read('repeats.jsonl')))
const byId = new Map(predictions.map(p => [p.id, p]))
assert.equal(predictions.length, cases.length)
for (const c of cases) {
  const p = byId.get(c.id)
  assert.ok(p && !p.invalid, c.id)
  for (const role of c.fix ? ['baseline', 'candidate', 'fix'] : ['baseline', 'candidate']) {
    const fact = facts[c[role]]
    const device = profiles[c.profile]
    const abi = device.supportedAbis.find(a => !fact.abis.length || fact.abis.includes(a))
    const supported = abi && device.sdkVersion >= fact.minSdk
    const observation = p.observations[role]
    assert.equal(observation.status, c.missingProfile ? 'unknown' : supported ? 'supported' : 'unsupported', c.id)
    if (supported && !c.missingProfile) assert.equal(observation.abi, abi, c.id)
  }
}
const repeated = cases.filter(c => c.origin === 'upstream' && !c.fix).map(c => byId.get(c.id))
assert.equal(lines(repeats), lines(repeated))
const summary = score(labels, predictions)
assert.ok(summary.passed)
assert.equal(read('summary.json'), json(summary))
assert.equal(read('report.md'), report(summary))
assert.equal(readFileSync('assets/benchmark-v2.svg', 'utf8'), chart(summary))
console.log(metadata.version, summary.all.exact, '/', summary.all.cases,
  'exact matches,', repeats.length, 'stable repeats. Frozen inputs, results and chart verified.')
