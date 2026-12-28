// With two fresh run directories, compare all paired reports. With no
// arguments, audit the published samples without launching any tool.
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import assert from 'node:assert/strict'
import { collect, score } from './score.mjs'
import { chart } from './chart.mjs'

const [baseline, candidate, out, repeat] = process.argv.slice(2)
if (Boolean(baseline) !== Boolean(candidate)) throw Error('Supply both run directories')
const data = baseline
  ? { before: collect(baseline), after: collect(candidate) }
  : JSON.parse(readFileSync(new URL('windows.json', import.meta.url), 'utf8'))
if (repeat) {
  data.alternating = { before: collect(join(repeat, 'before')), after: collect(join(repeat, 'after')) }
}
if (!baseline) assert.ok(data.alternating, 'Missing alternating check')
const result = score(data)
if (out) {
  writeFileSync(out, JSON.stringify(data, null, 2) + '\n', { flag: 'wx' })
  writeFileSync(out.replace(/\.json$/, '') + '.svg', chart(result), { flag: 'wx' })
} else if (!baseline) {
  assert.equal(readFileSync(new URL('windows.svg', import.meta.url), 'utf8'), chart(result))
}
console.table(result.rows.map(({ mode, profiles, base, current, reduction }) => ({
  mode, profiles,
  'before cold ms': base.cold, 'after cold ms': current.cold,
  'before warm ms': base.warm, 'after warm ms': current.warm,
  'warm drop %': (100 * reduction).toFixed(1),
  'before peak MiB': (base.peak / 1048576).toFixed(2), 'after peak MiB': (current.peak / 1048576).toFixed(2),
  'before children': base.children, 'after children': current.children
})))
console.log('16-profile warm median reduction of at least 20%:', result.passed)
if (!result.passed) process.exitCode = 1
if (result.alternating) console.log('Alternating 16-profile check', result.alternating)
