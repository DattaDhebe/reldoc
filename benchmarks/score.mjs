import assert from 'node:assert/strict'
import { digest, jsonl } from './corpus.mjs'

const fraction = (a, b) => b === 0 ? null : a / b
function metrics (tp, fp, fn) {
  return { tp, fp, fn, precision: fraction(tp, tp + fp), recall: fraction(tp, tp + fn) }
}
function meetsTarget ({ tp, fp, fn }) {
  return tp > 0 && tp * 100 >= 99 * (tp + fp) && tp * 100 >= 99 * (tp + fn)
}
const mandatory = key => key.includes('/NATIVE_MISSING:')
function keys (result) {
  return ['initial', 'blockers'].flatMap(stage =>
    (result[stage] ?? []).map(k => stage + '/' + k))
}

function evaluate ({ expect, id }, result) {
  assert.equal(result.id, id)
  assert([0, 1, 2].includes(result.exit), id)
  assert(Array.isArray(result.issues) && Array.isArray(result.blockers), id)
  assert.equal(Array.isArray(result.initial), Array.isArray(expect.initial), id)
  const expected = new Set(keys(expect))
  const actual = new Set(keys(result))
  assert.equal(actual.size, keys(result).length, 'Duplicate prediction ' + id)
  const missed = [...expected.difference(actual)]
  const extra = [...actual.difference(expected)]
  const required = [...expected].filter(mandatory)
  const requiredMisses = missed.filter(mandatory).length
  const correct = expect.exit === result.exit
  const exact = correct && !missed.length && !extra.length && !result.issues.length
  const mismatch = exact ? null : {
    id, expected: expect.exit, got: result.exit, missed, extra, issues: result.issues
  }
  return {
    expected: expect.exit, got: result.exit, correct, exact, mismatch,
    required: required.length, requiredMisses,
    finalGaps: required.filter(k => k.startsWith('blockers/')).length,
    hits: expected.size - missed.length, missed: missed.length, extra: extra.length,
    invalidEvidence: result.issues.length > 0
  }
}

function summarize (rows) {
  const count = f => rows.filter(f).length
  const sum = field => rows.reduce((n, r) => n + r[field], 0)
  const matrix = [0, 1, 2].map(i => [0, 1, 2].map(j => count(r => r.expected === i && r.got === j)))
  const [[tn, fp, abstainedClean], [passedBlocker, tp, abstainedBlocked], [unsafe, falseAlarm, incomplete]] = matrix
  const fn = passedBlocker + abstainedBlocked
  const decidable = tp + fn + tn + fp + abstainedClean
  const expectedIncomplete = unsafe + falseAlarm + incomplete
  const classified = decidable - abstainedClean - abstainedBlocked
  return {
    cases: rows.length, matrix,
    decision: {
      decidable, classified, coverage: fraction(classified, decidable),
      ...metrics(tp, fp, fn), tn, accuracy: fraction(tp + tn, decidable)
    },
    findings: metrics(sum('hits'), sum('extra'), sum('missed')),
    mandatory: {
      cases: count(r => r.required > 0),
      detectedCases: count(r => r.required > 0 && !r.requiredMisses && r.correct),
      initial: sum('required') - sum('finalGaps'), final: sum('finalGaps'),
      expected: sum('required'), detected: sum('required') - sum('requiredMisses')
    },
    incomplete: { expected: expectedIncomplete, recognized: incomplete, passed: unsafe },
    invalidEvidence: count(r => r.invalidEvidence),
    correctExits: count(r => r.correct), exact: count(r => r.exact)
  }
}

// Deliberately separate newly introduced blockers from the wider contract
// that also rejects pre-existing required gaps. This filter uses only frozen
// input facts. All real baselines are validated directly by Reference.java.
function cleanBaseline ({ baseline, policy, device, expect }) {
  if (expect.exit === 2) return false
  if (typeof baseline === 'string') return true
  if (device && baseline.minSdk > device.sdkVersion) return false
  const { modules, files } = baseline
  const abis = new Set(files.filter(p => !modules || modules[p.split('/')[0]] === 'install-time')
    .map(p => p.split('/')[modules ? 2 : 1]))
  const abi = (device?.supportedAbis ?? [...abis]).find(a => !abis.size || abis.has(a))
  if (!abi) return false
  const rules = [...(policy.libraries ?? [])]
  if (policy.flutter) {
    for (const name of ['libapp.so', 'libflutter.so']) rules.push({ name, required: true, module: 'base' })
  }
  return rules.every(rule => {
    if (rule.abis?.length && !rule.abis.includes(abi)) return true
    if (modules && modules[rule.module] !== 'install-time') return false
    const prefix = modules ? rule.module + '/' : ''
    return !rule.required || files.includes(prefix + 'lib/' + abi + '/' + rule.name)
  })
}

export function score (labels, predictions) {
  assert.equal(predictions.length, labels.length, 'Missing or extra rows')
  assert.equal(new Set(labels.map(row => row.id)).size, labels.length, 'Duplicate label')
  const results = labels.map((row, i) => evaluate(row, predictions[i]))
  const breakdown = field => Object.fromEntries(
    [...new Set(labels.map(row => row[field]))].sort().map(value =>
      [value, summarize(results.filter((_, i) => labels[i][field] === value))]))
  const all = summarize(results)
  const regressions = summarize(results.filter((_, i) => cleanBaseline(labels[i])))
  const { decision, findings, mandatory, incomplete } = all
  const group = breakdown('group')
  const gates = {
    independentDecisions: group.apk?.decision.decidable >= 1000,
    realAndSynthetic: group.delivery?.decision.decidable > 0 && group.apk?.decision.decidable > 0,
    decision: meetsTarget(decision) && decision.tn > 0,
    regressions: meetsTarget(regressions.decision) && meetsTarget(regressions.findings),
    findings: meetsTarget(findings),
    mandatory: mandatory.expected > 0 && mandatory.detectedCases === mandatory.cases &&
      mandatory.detected === mandatory.expected,
    incomplete: incomplete.expected > 0 && incomplete.expected === incomplete.recognized,
    coverage: decision.classified === decision.decidable,
    evidence: all.invalidEvidence === 0
  }
  return {
    schema: 1, labelsSha256: digest(jsonl(labels)), predictionsSha256: digest(jsonl(predictions)),
    all, regressions, group, origin: breakdown('origin'), family: breakdown('family'),
    mismatches: results.map(row => row.mismatch).filter(Boolean),
    gates, passed: Object.values(gates).every(Boolean)
  }
}
