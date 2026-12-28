import assert from 'node:assert/strict'
import test from 'node:test'
import { score } from './score.mjs'

// Small hand-written controls for the evaluator only. No app data or saved
// analyzer predictions are read here.
const missing = {
  id: 'NATIVE_MISSING', stage: 'candidate', profile: 'arm', module: 'base', path: 'lib/arm64-v8a/libapp.so'
}
const unsupported = {
  id: 'PROFILE_UNSUPPORTED', stage: 'candidate', profile: 'x86', module: 'base', path: ''
}
const dropped = { ...unsupported, id: 'SUPPORT_LOST' }
const lost = { ...unsupported, id: 'SUPPORT_LOST', profile: 'arm', stage: 'fix' }
const held = { project: 'second', split: 'held-out', origin: 'modified' }
const change = ({ stage, ...finding }, state) => ({ ...finding, state })
const plan = (id, overrides = {}) => ({
  id, project: 'first', pair: '1-2', profile: 'arm', origin: 'upstream', split: 'development',
  cleanBaseline: true, exit: 0, blockers: [], changes: [], ...overrides
})
const labels = [
  plan('clean'),
  plan('blocked', {
    origin: 'modified', exit: 1,
    blockers: [missing, { ...missing, path: 'lib/arm64-v8a/libflutter.so' }]
  }),
  plan('pre-existing', { cleanBaseline: false, profile: 'x86', exit: 1, blockers: [unsupported] }),
  plan('fixed', { ...held, blockers: [missing], changes: [change(missing, 'resolved')] }),
  plan('persistent', {
    ...held, exit: 1, blockers: [missing, { ...missing, stage: 'fix' }],
    changes: [change(missing, 'persistent')]
  }),
  plan('lost', {
    ...held, exit: 1, blockers: [missing, lost],
    changes: [change(missing, 'unverified'), change(lost, 'newly_introduced')]
  }),
  plan('incomplete', {
    project: 'fixture', pair: 'fixture-1-2', origin: 'generated', exit: 2, blockers: [missing]
  })
]
const predictions = (plans = labels) => plans.map(({ id, exit, blockers, changes }) =>
  structuredClone({ id, exit, blockers, changes }))
const row = (rows, id) => rows.find(r => r.id === id)

test('counts genuine projects, pairs, profiles and cases independently, with one decision per verification', () => {
  const p = predictions().reverse()
  row(p, 'blocked').blockers.reverse()
  row(p, 'fixed').changes[0].message = 'presentation detail'
  row(p, 'fixed').blockers[0].evidence = 'other metadata'
  const s = score(labels, p)
  assert(s.passed)
  assert.deepEqual(s.mismatches, [])
  assert.deepEqual([s.all.projects, s.all.pairs, s.all.profiles, s.all.cases], [2, 2, 2, 7])
  assert.deepEqual(s.all.matrix, [[2, 0, 0, 0], [0, 4, 0, 0], [0, 0, 1, 0]])
  assert.deepEqual(s.all.findings, { tp: 9, fp: 0, fn: 0, precision: 1, recall: 1 })
  assert.deepEqual(s.all.mandatory, {
    expected: 7, detected: 7, cases: 5, detectedCases: 5,
    candidate: { expected: 6, detected: 6 }, fix: { expected: 1, detected: 1 }
  })
  assert.equal(s.all.verification.matched, 4)
  assert.equal(s.origins.generated.projects, 0)
  assert.equal(s.origins.generated.pairs, 0)
  assert.equal(s.origins.upstream.cases, 2)
  assert.equal(s.origins.modified.cases, 4)
  assert.equal(s.projects.first.pairs, 1)
  assert.equal(s.splits.development.cases, 4)
  assert.deepEqual(s.splits['held-out'], s.projects.second)
})

test('undefined rates remain null and a partial suite cannot clear full-suite gates', () => {
  const plans = [plan('one')]
  const s = score(plans, predictions(plans))
  assert.equal(s.all.decision.precision, null)
  assert.equal(s.all.decision.recall, null)
  assert.equal(s.all.decision.accuracy, 1)
  assert.equal(s.all.findings.precision, null)
  assert.equal(s.all.findings.recall, null)
  assert(!s.passed)
  const { decision } = score(labels, predictions()).origins.generated
  assert.deepEqual(decision, {
    tp: 0, fp: 0, fn: 0, tn: 0, decidable: 0, classified: 0,
    precision: null, recall: null, accuracy: null, coverage: null
  })
})

test('exit accuracy cannot hide a missing path or a wrong stage, device, module, ABI or filename', () => {
  for (const patch of [null, { stage: 'fix' }, { profile: 'other' }, { module: 'camera' },
    { path: 'lib/x86/libapp.so' }, { path: 'lib/arm64-v8a/libApp.so' }]) {
    const p = predictions()
    const { blockers } = row(p, 'blocked')
    if (patch) Object.assign(blockers[0], patch)
    else blockers.shift()
    const s = score(labels, p)
    assert.equal(s.all.decision.accuracy, 1)
    assert.equal(s.all.findings.fn, 1)
    assert.equal(s.all.findings.fp, patch ? 1 : 0)
    assert.equal(s.all.mandatory.candidate.detected, 5)
    assert.equal(s.all.mandatory.detectedCases, 4)
    assert.deepEqual(s.mismatches[0].missedBlockers, [missing])
    assert.deepEqual(s.origins.modified.mismatches, ['blocked'])
    assert(!s.gates.mandatory)
    assert(!s.passed)
  }
})

test('verified state must match its exact finding even if state totals and exits are unchanged', () => {
  const p = predictions()
  const [a, b] = row(p, 'lost').changes
  a.state = 'newly_introduced'
  b.state = 'unverified'
  const s = score(labels, p)
  assert.equal(s.all.decision.accuracy, 1)
  assert.equal(s.all.findings.recall, 1)
  assert.equal(s.all.verification.matched, 2)
  assert.deepEqual(s.projects.second.verification.states.unverified, { expected: 1, actual: 1, matched: 0 })
  assert.deepEqual(s.splits['held-out'].mismatches, ['lost'])
  assert.equal(s.mismatches[0].missedChanges.length, 2)
  assert.equal(s.mismatches[0].extraChanges.length, 2)
  assert(!s.gates.verification)
  assert(!s.passed)
})

test('the clean subset and assignment to groups depend solely on frozen labels', () => {
  const p = predictions()
  Object.assign(row(p, 'pre-existing'), {
    cleanBaseline: true, project: 'second', split: 'held-out', exit: 0, blockers: []
  })
  const s = score(labels, p)
  assert.equal(s.cleanBaseline.cases, 6)
  assert.equal(s.cleanBaseline.decision.decidable, 5)
  assert.equal(s.cleanBaseline.incomplete.expected, 1)
  assert.equal(s.cleanBaseline.findings.recall, 1)
  assert(s.gates.cleanBaseline)
  assert.equal(s.all.decision.fn, 1)
  assert.equal(s.all.decision.recall, 3 / 4)
  assert.deepEqual(s.projects.first.mismatches, ['pre-existing'])
  assert.deepEqual(s.splits['held-out'].mismatches, [])
  assert(!s.passed)
})

test('abstentions on both classes lower coverage and count as misses on expected blocks', () => {
  const p = predictions()
  row(p, 'clean').exit = 2
  row(p, 'persistent').exit = 2
  const s = score(labels, p)
  assert.deepEqual(s.all.incomplete, { expected: 1, actual: 3, recognized: 1, passed: 0 })
  assert.equal(s.all.decision.fn, 1)
  assert.equal(s.all.decision.accuracy, 4 / 6)
  assert.equal(s.all.decision.coverage, 4 / 6)
  assert.equal(s.all.mandatory.detected, 7)
  assert.equal(s.all.mandatory.detectedCases, 4)
  assert(!s.gates.mandatory)
  assert(!s.gates.coverage)
})

test('a known blocker in an incomplete case counts and even an invalid pass is unsafe', () => {
  for (const patch of [{}, { invalid: 'no report' }]) {
    const p = predictions()
    Object.assign(row(p, 'incomplete'), { exit: 0, blockers: [], ...patch })
    const s = score(labels, p)
    assert.deepEqual(s.all.incomplete, { expected: 1, actual: 0, recognized: 0, passed: 1 })
    assert.equal(s.all.decision.tn, 2)
    assert.equal(s.all.findings.fn, 1)
    assert(!s.gates.incomplete)
    assert(!s.passed)
  }
})

test('missing and malformed reports keep their denominators and cannot be credited', () => {
  for (const patch of [null, { exit: '1' }, { invalid: '' }, { invalid: 'no report' },
    { blockers: null }, { blockers: [missing, missing] }, { blockers: [{ ...missing, path: '' }] },
    { changes: undefined }, { changes: [change(missing, 'typo')] },
    { changes: [change(missing, 'persistent'), change(missing, 'resolved')] }]) {
    const p = predictions().filter(r => r.id !== 'persistent')
    if (patch) p.push({ ...row(predictions(), 'persistent'), ...patch })
    const s = score(labels, p)
    assert.equal(s.all.invalidEvidence, 1)
    assert.equal(s.all.matrix[1][3], 1)
    assert.equal(s.all.decision.coverage, 5 / 6)
    assert.equal(s.all.decision.fn, 1)
    assert.equal(s.all.findings.fn, 2)
    assert.equal(s.all.verification.matched, 3)
    assert.equal(s.all.exact, 6)
    assert(s.mismatches[0].invalid)
    assert(!s.gates.evidence)
    assert(!s.passed)
  }
})

test('a missing report cannot masquerade as an expected incomplete result', () => {
  const s = score(labels, predictions().slice(0, -1))
  assert.equal(s.all.incomplete.recognized, 0)
  assert.equal(s.all.decision.coverage, 1)
  assert.equal(s.all.matrix[2][3], 1)
  assert(!s.gates.incomplete)
  assert(!s.gates.evidence)
  assert(!s.passed)
})

test('the 99 percent threshold admits the boundary for decision and finding precision and recall', () => {
  for (const rate of ['precision', 'recall']) {
    const alarm = rate === 'precision'
    const blocked = { exit: 1, blockers: [dropped], profile: 'x86' }
    const plans = [
      ...Array.from({ length: alarm ? 99 : 100 }, (_, i) => plan(String(i), blocked)),
      ...['a', 'b', 'c'].map(id => plan(id, { profile: 'x86' }))
    ]
    const p = predictions(plans)
    for (const i of [0, 1]) {
      Object.assign(alarm ? p.at(-1 - i) : p[i], alarm ? blocked : { exit: 0, blockers: [] })
      const s = score(plans, p)
      assert.equal(s.all.decision[rate], alarm ? 99 / (100 + i) : (99 - i) / 100)
      assert.equal(s.all.findings[rate], s.all.decision[rate])
      assert.equal(s.gates.decision, i === 0)
      assert.equal(s.gates.cleanBaseline, i === 0)
      assert.equal(s.gates.findings, i === 0)
    }
  }
})

test('high overall scores cannot hide a regression on clean baselines', () => {
  const plans = Array.from({ length: 100 }, (_, i) =>
    plan(String(i), { exit: 1, profile: 'x86', blockers: [i === 0 ? dropped : unsupported], cleanBaseline: i === 0 }))
  plans.push(plan('pass'))
  const p = predictions(plans)
  Object.assign(p[0], { exit: 0, blockers: [] })
  const s = score(plans, p)
  assert(s.gates.decision && s.gates.findings)
  assert.equal(s.cleanBaseline.decision.recall, 0)
  assert(!s.gates.cleanBaseline)
})

test('ambiguous IDs, bad labels and leakage across whole-project splits are rejected', () => {
  assert.throws(() => score([...labels, plan('clean')], []), /Duplicate label/)
  assert.throws(() => score(labels, [...predictions(), { id: 'extra' }]), /Unknown prediction/)
  assert.throws(() => score(labels, [...predictions(), { id: 'fixed' }]), /Duplicate prediction/)
  assert.throws(() => score([plan('bad', { cleanBaseline: null })], []), /metadata/)
  assert.throws(() => score([plan('bad', { changes: null })], []), /invalid label/)
  const leaked = plan('leaked', { split: 'held-out', pair: '2-3', origin: 'modified' })
  assert.throws(() => score([...labels, leaked], []), /both splits/)
})
