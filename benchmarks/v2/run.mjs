import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { catalog, digest } from './provision.mjs'
import { hashes, json, lines, materialize, profiles } from './corpus.mjs'
import { audit, read } from './freeze.mjs'
import { inspect } from './reference.mjs'
import { observe } from './observe.mjs'
import { score } from './score.mjs'
import { chart, report } from './report.mjs'

const args = process.argv.slice(2)
const development = args.length === 1 && args[0] === '--development'
assert.ok(development || !args.length, 'Usage: node benchmarks/v2/run.mjs [--development]')
const bin = resolve(process.env.CARGO_TARGET_DIR || 'target', 'release',
  process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
const version = execFileSync(bin, ['--version'], { encoding: 'utf8' }).trim()
const manifest = readFileSync('Cargo.toml', 'utf8').match(/^version = "([^"]+)"/m)[1]
assert.equal(version, 'reldoc ' + manifest, 'Rebuild the current checkout')
const out = development ? 'target/benchmark-v2-dev' : 'target/benchmark-v2'
mkdirSync(out, { recursive: true })
const frozen = audit()
const temp = mkdtempSync(resolve('target/benchmark-v2-'))
const store = (name, data) => writeFileSync(join(out, name), data)

function measure (c, files) {
  const work = mkdtempSync(join(temp, 'case-'))
  const device = profiles[c.profile]
  const policy = join(work, 'policy.json')
  const profile = join(work, c.profile + '.json')
  writeFileSync(policy, json(c.policy))
  if (!c.missingProfile) writeFileSync(profile, json(device))
  const args = [c.fix ? 'verify' : 'compare', files[c.baseline], files[c.candidate]]
  if (c.fix) args.push(files[c.fix])
  args.push('--format', 'json', '--policy', policy, '--devices', profile, '--locale', 'en')
  const { status, stdout, stderr, error } = spawnSync(bin, args,
    { encoding: 'utf8', windowsHide: true, timeout: 90000, maxBuffer: 8 << 20 })
  if (error) throw error
  if (!stdout.trim()) {
    console.error(c.id, stderr.slice(0, 500))
    return { id: c.id, exit: status, invalid: 'No JSON report' }
  }
  return observe(c, device, frozen, status, JSON.parse(stdout))
}

try {
  const projects = catalog.projects.filter(p => !development || p.split === 'development')
  const files = materialize(temp, projects)
  const before = hashes(files)
  for (const [id, hash] of Object.entries(before)) assert.equal(hash, frozen.apks[id], id)
  const actual = inspect(files)
  for (const [id, facts] of Object.entries(actual)) assert.deepEqual(facts, frozen.facts[id], id)
  const predictions = []
  const repeats = []
  const splits = development ? ['development'] : ['development', 'held-out']
  for (const split of splits) {
    console.log('Evaluating', split)
    const batch = []
    for (const c of frozen.cases.filter(c => c.split === split)) {
      const result = measure(c, files)
      batch.push(result)
      if (result.invalid) console.error(c.id, result.invalid)
      // Repeat every untouched release comparison in a fresh process. These
      // observations are checked for stability but never counted as new cases.
      if (c.origin === 'upstream' && !c.fix) {
        const repeated = measure(c, files)
        assert.deepEqual(repeated, result, 'Non-repeatable observation ' + c.id)
        repeats.push(repeated)
      }
    }
    const group = score(frozen.labels.filter(l => l.split === split), batch)
    console.log(split, group.all.exact, '/', group.all.cases, 'exact')
    if (group.mismatches.length) console.error(json(group.mismatches.slice(0, 4)))
    if (split === 'development') assert.ok(group.passed, 'Development checks failed, stopping before held-out projects')
    predictions.push(...batch)
  }
  assert.deepEqual(hashes(files), before, 'Input APKs changed')
  const labels = frozen.labels.filter(l => splits.includes(l.split))
  const summary = score(labels, predictions)
  store('predictions.jsonl', lines(predictions))
  store('repeats.jsonl', lines(repeats))
  store('summary.json', json(summary))
  store('report.md', report(summary))
  store('benchmark-v2.svg', chart(summary))
  store('run.json', json({
    version, platform: process.platform, arch: process.arch, node: process.version,
    binary: digest(readFileSync(bin)), freeze: digest(read('freeze.json')),
    predictions: digest(lines(predictions)), repeats: digest(lines(repeats)),
    source: execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim()
  }))
  console.log(out, summary.all.exact, 'exact matches,', repeats.length, 'repeat comparisons')
  assert.ok(summary.passed, 'Benchmark gates failed')
} finally {
  rmSync(temp, { recursive: true, force: true })
}
