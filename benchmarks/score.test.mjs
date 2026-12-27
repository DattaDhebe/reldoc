import test from 'node:test'
import assert from 'node:assert/strict'
import { score } from './score.mjs'
import { observe } from './observe.mjs'
import { readRows } from './corpus.mjs'

// Mutate a perfect hypothetical prediction file. These unit tests exercise
// the evaluator only. No predictions here are used in benchmark results.
const plans = readRows('benchmarks/v1/labels.jsonl')
const predicted = () => plans.map(({ id, expect }) => ({ id, issues: [], ...structuredClone(expect) }))

test('a complete and exact control file clears every gate', () => {
  const s = score(plans, predicted())
  assert(s.passed)
  assert.equal(s.all.decision.accuracy, 1)
  assert.equal(s.all.mandatory.cases, s.all.mandatory.detectedCases)
  assert.equal(s.family.invalid.decision.precision, null)
  assert.equal(s.all.incomplete.expected, s.all.incomplete.recognized)
})
test('a second missing library matters even if the exit remains 1', () => {
  const p = predicted()
  p.find(x => x.id === 'localsend-both').blockers.pop()
  const s = score(plans, p)
  assert.equal(s.all.decision.recall, 1)
  assert.equal(s.all.findings.fn, 1)
  assert.equal(s.gates.mandatory, false)
  assert(!s.passed)
})
test('an initial finding on the wrong ABI is both a miss and a false positive', () => {
  const p = predicted()
  const row = p.find(x => x.id === 'aab-verify-armv7-es')
  row.initial[0] = row.initial[0].replace('armeabi-v7a', 'x86')
  const s = score(plans, p)
  assert.equal(s.all.findings.fp, 1)
  assert.equal(s.all.findings.fn, 1)
  assert(!s.gates.mandatory)
})
test('incomplete or invalid cases can never be treated as clean negatives', () => {
  const p = predicted()
  p.find(x => x.id === 'aab-missing-java').exit = 0
  const s = score(plans, p)
  assert.equal(s.all.incomplete.passed, 1)
  assert.equal(s.all.decision.tn, s.all.matrix[0][0])
  assert(!s.gates.incomplete)
  assert(!s.passed)
})
test('abstention on either class reduces coverage and accuracy', () => {
  const p = predicted()
  p.find(x => x.exit === 1).exit = 2
  p.find(x => x.exit === 0).exit = 2
  const s = score(plans, p)
  assert.equal(s.all.decision.fn, 1)
  assert.equal(s.all.decision.accuracy, 1 - 2 / s.all.decision.decidable)
  assert(!s.gates.coverage)
  assert(!s.passed)
})
test('decision precision and recall gates enforce the 99 percent threshold', () => {
  for (const target of [0, 1]) {
    const p = predicted()
    for (const row of p.filter(x => x.exit === target).slice(0, 12)) row.exit = 1 - target
    assert.equal(score(plans, p).gates.decision, false)
  }
})
test('dropped, reordered or repeated predictions fail closed', () => {
  const p = predicted()
  assert.throws(() => score(plans, p.slice(1)))
  assert.throws(() => score(plans, p.toReversed()))
  p[2] = p[1]
  assert.throws(() => score(plans, p))
  const q = predicted()
  const { blockers } = q.find(x => x.exit === 1)
  blockers.push(blockers[0])
  assert.throws(() => score(plans, q))
})
test('a report claiming success without device evidence fails the evidence gate', () => {
  const observation = { status: 'unknown', abi: 'arm64-v8a', splits: [] }
  const report = {
    schema_version: 1, status: 'pass', exit_code: 0, deny_warnings: false,
    comparison: {
      errors: [], libraries: [], findings: [],
      devices: [{ profile: 'profile', baseline: observation, candidate: observation }]
    }
  }
  const row = observe({ id: 'bad', policy: {}, device: {}, hashes: {} },
    { status: 0, stderr: '', stdout: JSON.stringify(report) })
  assert(row.issues.includes('incomplete evidence and verdict disagree'))
  const p = predicted()
  p[0].issues = row.issues
  assert(!score(plans, p).gates.evidence)
})

test('a supplied device cannot be silently skipped or replaced by an archive result', () => {
  const { id, baseline, candidate, policy, device } = plans[0]
  for (const status of ['archive_only', 'unsupported']) {
    const observation = { status, abi: device.supportedAbis[0] }
    const report = {
      schema_version: 1, status: 'pass', exit_code: 0, deny_warnings: false,
      comparison: {
        errors: [], libraries: [], findings: [],
        devices: [{
          profile: 'profile', sdk_version: device.sdkVersion, supported_abis: device.supportedAbis,
          baseline: observation, candidate: observation, budget: 'not_configured', max_download_growth_bytes: null
        }]
      }
    }
    const row = observe({ id, device, baseline, candidate, policy, hashes: {} },
      { status: 0, stderr: '', stdout: JSON.stringify(report) })
    assert(row.issues.includes('candidate support mismatch'))
  }
})

test('an incorrect exit cannot clear mandatory detection by listing every path', () => {
  const p = predicted()
  p.find(x => x.id === 'localsend-app').exit = 0
  const s = score(plans, p)
  assert.equal(s.all.findings.recall, 1)
  assert.equal(s.all.mandatory.cases - s.all.mandatory.detectedCases, 1)
  assert(!s.gates.mandatory)
})
