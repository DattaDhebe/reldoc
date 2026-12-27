import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { basename } from 'node:path'
import { readFileSync } from 'node:fs'
import { syntheticCases } from './labels.mjs'
import { moduleCases } from './modules.mjs'
import { realCases } from './real.mjs'

export const digest = data => createHash('sha256').update(data).digest('hex')
export const jsonl = rows => rows.map(row => JSON.stringify(row) + '\n').join('')
export const readRows = file => readFileSync(file, 'utf8').trimEnd().split(/\r?\n/).map(line => JSON.parse(line))

// Freeze full plans. Budget boundaries are defined relative to the independent
// measurement. The exact byte values and selected splits are recorded per run.
export function label ({ reference, ...row }) {
  if (reference || row.origin === 'real') {
    for (const name of ['baseline', 'candidate', 'fix']) {
      if (row[name]) row[name] = basename(row[name])
    }
    const match = /^aab-growth-(equal|over)-/.exec(row.id)
    if (match) {
      const offset = match[1] === 'equal' ? 0 : 1
      const delta = reference.candidate.max - reference.baseline.max
      assert.equal(row.policy.max_download_growth_bytes, delta - offset)
      row.policy = { ...row.policy, max_download_growth_bytes: offset ? 'delta-1' : 'delta' }
    }
  }
  return row
}

function signature ({ device, policy, baseline, candidate, fix, fault }) {
  const build = b => b && [b.minSdk, b.files.toSorted(), b.modules]
  const rules = (policy.libraries ?? []).map(r =>
    JSON.stringify([r.module, r.name, r.required, (r.abis ?? []).toSorted()])).sort()
  // Ignore metadata and presentation differences that do not affect a decision.
  return JSON.stringify([build(baseline), build(candidate), build(fix), fault,
    device?.supportedAbis, device?.sdkVersion, rules, !!policy.flutter,
    !!policy.deny_warnings, policy.max_download_growth_bytes])
}

export function corpus (realDir) {
  const tagged = (group, rows) => rows.map(row => ({ group, origin: 'synthetic', ...row }))
  const primary = tagged('apk', syntheticCases())
  const synthetic = [...primary, ...tagged('modules', moduleCases())]
  assert(primary.filter(row => row.expect.exit !== 2).length >= 1000)
  assert.equal(new Set(synthetic.map(signature)).size, synthetic.length, 'Repeated synthetic inputs')
  const rows = realDir ? [...synthetic, ...tagged('delivery', realCases(realDir))] : synthetic
  assert.equal(new Set(rows.map(row => row.id)).size, rows.length, 'Duplicate IDs')
  for (const { id, fix, expect } of rows) {
    assert.match(id, /^[a-zA-Z0-9_.-]+$/)
    assert([0, 1, 2].includes(expect.exit))
    assert.equal(!!fix, Array.isArray(expect.initial), id)
    if (expect.exit !== 2) assert.equal(expect.exit === 1, expect.blockers.length > 0, id)
    for (const list of [expect.blockers, expect.initial ?? []]) assert.equal(list.length, new Set(list).size)
  }
  return rows
}
