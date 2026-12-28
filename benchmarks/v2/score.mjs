import assert from 'node:assert/strict'

const exits = [0, 1, 2]
const stages = ['candidate', 'fix']
const states = ['resolved', 'persistent', 'newly_introduced', 'unverified']
const origins = ['upstream', 'modified', 'generated']
const splits = ['development', 'held-out']
const named = value => typeof value === 'string' && value.trim().length > 0
const mandatory = finding => finding.id === 'NATIVE_MISSING'
const fraction = (a, b) => b === 0 ? null : a / b
const meetsTarget = result => result.precision >= 0.99 && result.recall >= 0.99

// Only the stable finding identity matters. The same path can be a blocker
// at both stages, but a verification change must have exactly one state.
function index (items, field, allowed) {
  if (!Array.isArray(items)) return null
  const entries = new Map()
  for (const item of items) {
    if (!allowed.includes(item?.[field])) return null
    const { id, profile, module, path } = item
    if (![id, profile, module].every(named) || typeof path !== 'string' ||
        (id.startsWith('NATIVE_') && !named(path))) return null
    const identity = [id, profile, module, path]
    if (field === 'stage') identity.push(item.stage)
    const key = JSON.stringify(identity)
    if (entries.has(key)) return null
    entries.set(key, { id, profile, module, path, [field]: item[field] })
  }
  return entries
}

function read (row) {
  if (!row) return { invalid: 'missing prediction' }
  if (Object.hasOwn(row, 'invalid')) {
    return { invalid: named(row.invalid) ? row.invalid : 'invalid prediction' }
  }
  if (!exits.includes(row.exit)) return { invalid: 'invalid exit' }
  const blockers = index(row.blockers, 'stage', stages)
  const changes = index(row.changes, 'state', states)
  if (!blockers || !changes) return { invalid: 'invalid or duplicate findings or changes' }
  return { exit: row.exit, blockers, changes }
}

function compare (expected, actual = new Map()) {
  const matched = []
  const missed = []
  const extra = []
  for (const [key, item] of expected) {
    if (actual.has(key) && actual.get(key).state === item.state) matched.push(item)
    else missed.push(item)
  }
  for (const [key, item] of actual) {
    if (!expected.has(key) || expected.get(key).state !== item.state) extra.push(item)
  }
  return { matched, missed, extra }
}

function evaluate (label, prediction) {
  const expected = read(label)
  assert(!expected.invalid, label.id + ' invalid label')
  const actual = read(prediction)
  const blockers = compare(expected.blockers, actual.blockers)
  const changes = compare(expected.changes, actual.changes)
  const correct = expected.exit === actual.exit
  const exact = correct && !blockers.missed.length && !blockers.extra.length &&
    !changes.missed.length && !changes.extra.length
  const mismatch = exact ? null : {
    id: label.id, expected: label.exit, actual: actual.exit ?? null,
    ...(actual.invalid && { invalid: actual.invalid, reportedExit: prediction?.exit ?? null }),
    missedBlockers: blockers.missed, extraBlockers: blockers.extra,
    missedChanges: changes.missed, extraChanges: changes.extra
  }
  return { label, actual: actual.exit, reported: prediction?.exit, blockers, changes, correct, mismatch }
}

function metrics (tp, fp, fn) {
  return { tp, fp, fn, precision: fraction(tp, tp + fp), recall: fraction(tp, tp + fn) }
}

function totals (rows, field, filter = () => true) {
  const count = part => rows.reduce((sum, row) => sum + row[field][part].filter(filter).length, 0)
  const matched = count('matched')
  return { expected: matched + count('missed'), actual: matched + count('extra'), matched }
}

function summarize (rows) {
  // Expected rows 0, 1, 2. Actual columns 0, 1, 2, invalid or missing.
  const matrix = exits.map(() => [0, 0, 0, 0])
  for (const row of rows) matrix[row.label.exit][row.actual ?? 3]++
  const [[tn, fp, cleanAbstained, cleanInvalid], [passed, tp, blockedAbstained, blockedInvalid],
    [unsafe, alarm, recognized, invalid]] = matrix
  const classified = tp + fp + tn + passed
  const fn = passed + blockedAbstained + blockedInvalid
  const decidable = tn + fp + cleanAbstained + cleanInvalid + tp + fn
  const real = rows.filter(row => row.label.origin !== 'generated')
  const { expected, actual, matched } = totals(rows, 'blockers')
  const required = rows.filter(row => row.label.blockers.some(mandatory))
  const paths = stage => {
    const { expected, matched } = totals(required, 'blockers', f => mandatory(f) && f.stage === stage)
    return { expected, detected: matched }
  }
  const candidate = paths('candidate')
  const fix = paths('fix')
  const mismatches = rows.filter(row => row.mismatch).map(row => row.label.id)
  return {
    cases: rows.length,
    projects: new Set(real.map(({ label }) => label.project)).size,
    pairs: new Set(real.map(({ label }) => JSON.stringify([label.project, label.pair]))).size,
    profiles: new Set(rows.map(({ label }) => label.profile)).size,
    matrix,
    decision: {
      ...metrics(tp, fp, fn), tn, decidable, classified,
      coverage: fraction(classified, decidable), accuracy: fraction(tp + tn, decidable)
    },
    findings: metrics(matched, actual - matched, expected - matched),
    mandatory: {
      cases: required.length,
      detectedCases: required.filter(row => row.correct && !row.blockers.missed.some(mandatory)).length,
      expected: candidate.expected + fix.expected, detected: candidate.detected + fix.detected,
      candidate, fix
    },
    incomplete: {
      expected: unsafe + alarm + recognized + invalid,
      actual: cleanAbstained + blockedAbstained + recognized,
      recognized,
      // Even a structurally invalid report claiming a pass is unsafe here.
      passed: rows.filter(row => row.label.exit === 2 && row.reported === 0).length
    },
    verification: {
      ...totals(rows, 'changes'),
      states: Object.fromEntries(states.map(state =>
        [state, totals(rows, 'changes', change => change.state === state)]))
    },
    invalidEvidence: cleanInvalid + blockedInvalid + invalid,
    correctExits: rows.filter(row => row.correct).length,
    exact: rows.length - mismatches.length, mismatches
  }
}

export function score (labels, predictions) {
  const ids = new Set()
  const assignments = new Map()
  for (const { id, project, pair, profile, origin, split, cleanBaseline, exit } of labels) {
    assert([id, project, pair, profile].every(named) && origins.includes(origin) &&
      splits.includes(split) && typeof cleanBaseline === 'boolean' && exits.includes(exit), 'Invalid label metadata')
    assert(!ids.has(id), 'Duplicate label ' + id)
    ids.add(id)
    assert(!assignments.has(project) || assignments.get(project) === split, 'Project in both splits: ' + project)
    assignments.set(project, split)
  }
  const byId = new Map()
  for (const prediction of predictions) {
    assert(ids.has(prediction?.id), 'Unknown prediction ID')
    assert(!byId.has(prediction.id), 'Duplicate prediction ' + prediction.id)
    byId.set(prediction.id, prediction)
  }
  // Frozen labels define every denominator and group, independent of output.
  const rows = labels.map(label => evaluate(label, byId.get(label.id)))
  const breakdown = field => Object.fromEntries(
    [...new Set(labels.map(label => label[field]))].sort().map(name =>
      [name, summarize(rows.filter(row => row.label[field] === name))]))
  const all = summarize(rows)
  const cleanBaseline = summarize(rows.filter(row => row.label.cleanBaseline))
  const { decision, findings, mandatory, incomplete, verification } = all
  const gates = {
    decision: meetsTarget(decision) && decision.tn > 0,
    findings: meetsTarget(findings),
    cleanBaseline: meetsTarget(cleanBaseline.decision) && meetsTarget(cleanBaseline.findings),
    coverage: decision.coverage === 1,
    mandatory: mandatory.expected > 0 && mandatory.detected === mandatory.expected &&
      mandatory.detectedCases === mandatory.cases,
    incomplete: incomplete.expected > 0 && incomplete.recognized === incomplete.expected,
    verification: verification.expected > 0 && verification.matched === verification.expected &&
      verification.matched === verification.actual,
    evidence: all.invalidEvidence === 0
  }
  return {
    all, origins: breakdown('origin'), splits: breakdown('split'), projects: breakdown('project'),
    cleanBaseline, mismatches: rows.map(row => row.mismatch).filter(Boolean),
    gates, passed: Object.values(gates).every(Boolean)
  }
}
