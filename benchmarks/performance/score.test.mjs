import assert from 'node:assert/strict'
import { test } from 'node:test'
import { cases, score, verifyCoverage } from './score.mjs'

const sha = 'a'.repeat(64)
function pair () {
  const before = {
    machine: {
      binary: sha, version: 'reldoc 0.4.0', cpu: 'example', logicalCpus: 2, ramBytes: 1024,
      os: 'example', arch: 'example', node: '24', java: '17', jar: sha, policy: sha, aab: [sha, sha]
    },
    samples: cases.flatMap(([mode, profiles]) => {
      const times = mode === 'delivery' && profiles !== 16 ? [400, 100] : [400, 100, 30, 900]
      return times.map((ms, sample) => ({
        mode, profiles, phase: sample ? 'warm' : 'cold', sample, ms,
        exit: 1, peakBytes: 2000000, subprocesses: 8, reportSha256: sha
      }))
    })
  }
  const after = structuredClone(before)
  after.machine.version = 'reldoc 0.5.0'
  after.machine.binary = 'b'.repeat(64)
  const primary = after.samples.find(s => s.mode === 'delivery' && s.profiles === 16 && s.sample === 1)
  primary.ms = 80
  return { before, after, primary }
}

test('only the preselected warm median determines the 20% target', () => {
  const data = pair()
  const { rows, passed } = score(data)
  assert.ok(passed)
  assert.equal(rows.length, 9)
  assert.equal(rows[0].base.cold, 400)
  assert.equal(rows[0].base.warm, 100)
  data.primary.ms = 80.001
  assert.equal(score(data).passed, false)
})

test('chart versions and distinct binaries are mandatory even when timings pass', () => {
  const { before, after } = pair()
  assert.throws(() => score({ before: after, after: before }), /Unexpected release/)
  for (const key of ['before', 'after']) {
    const run = pair()
    run[key].machine.version = 'reldoc 0.5.1'
    assert.throws(() => score(run), /Unexpected release/)
  }
  after.machine.binary = before.machine.binary
  assert.throws(() => score({ before, after }), /binaries must differ/)
})

test('an alternating repeat needs the same inputs and results and cannot replace the main run', () => {
  const data = pair()
  function subset ({ machine, samples }) {
    return structuredClone({ machine, samples: samples.filter(s => s.mode === 'delivery' && s.profiles === 16) })
  }
  data.alternating = { before: subset(data.before), after: subset(data.after) }
  data.primary.ms = 100
  const result = score(data)
  assert.equal(result.passed, false)
  assert.equal(result.alternating.reduction, 0.2)
  for (const change of [
    d => { d.before.machine.cpu = 'different' },
    d => { d.after.machine.binary = 'f'.repeat(64) },
    d => d.before.samples.pop(),
    d => { for (const run of Object.values(d)) for (const s of run.samples) s.reportSha256 = 'c'.repeat(64) }
  ]) {
    const broken = structuredClone(data)
    change(broken.alternating)
    assert.throws(() => score(broken))
  }
})

function delivery () {
  const rows = [
    ['armeabi-v7a', ['es'], 28, 320, ['base-armeabi_v7a.apk', 'base-master.apk']],
    ['arm64-v8a', ['ar'], 34, 420, ['base-arm64_v8a_2.apk', 'base-master_2.apk']],
    ['arm64-v8a', ['en', 'fr'], 34, 420, ['base-arm64_v8a_2.apk', 'base-master_2.apk']],
    ['x86_64', ['ja'], 34, 420, ['base-master_2.apk', 'base-x86_64_2.apk']]
  ]
  const devices = []
  const libraries = []
  const findings = []
  for (let i = 0; i < 16; i++) {
    const [abi, locales, sdk, density, splits] = rows[i % 4]
    const profile = 'profile-' + String(i).padStart(2, '0')
    const side = max => ({
      abi, status: 'supported', modules: ['base'], unknown_modules: [], splits: [...splits],
      tool_version: '1.18.3', download: { min: max, max }
    })
    devices.push({
      profile, supported_abis: [abi], supported_locales: [...locales], sdk_version: sdk,
      screen_density: density + 10 * Math.floor(i / 4),
      baseline: side(9000), candidate: side(8900), download_delta: -100
    })
    const library = {
      profile, abi, module: 'base', path: `lib/${abi}/libvoice.so`, baseline: 'present',
      candidate: i % 4 === 0 ? 'missing' : 'present'
    }
    libraries.push({ ...library, required: true })
    if (i % 4 === 0) findings.push({ ...library, id: 'NATIVE_MISSING', severity: 'error' })
  }
  return { devices, libraries, findings, errors: [] }
}

test('validate exact coverage even if both binaries make the same mistake', () => {
  const check = report => verifyCoverage('delivery', 16, report)
  check(delivery())
  for (const change of [
    r => { r.findings[1].profile = 'profile-00' },
    r => { r.findings[1].profile = 'profile-05' },
    r => { r.findings[0].severity = 'warning' },
    r => { r.devices[2].supported_locales.reverse() },
    r => { r.devices[15].screen_density -= 10 },
    r => { r.devices[0].baseline.abi = 'x86_64' },
    r => { r.devices[1].candidate.splits = r.devices[0].candidate.splits },
    r => { r.devices[3].baseline.splits.reverse() },
    r => { r.devices[4].candidate.status = 'unknown' },
    r => { r.devices[0].candidate.download.min = 0 },
    r => { r.devices[0].download_delta = 100 },
    r => { r.libraries[0].candidate = 'present' },
    r => r.libraries.pop(),
    r => r.errors.push('missing evidence')
  ]) {
    const report = delivery()
    change(report)
    assert.throws(() => check(report), assert.AssertionError)
  }
})

test('refuse missing, repeated, incorrect or incomparable performance observations', () => {
  for (const change of [
    d => d.after.samples.pop(),
    d => { d.primary.sample = 0 },
    d => { d.after.machine.java = '18' },
    d => { d.after.machine.aab[1] = 'f'.repeat(64) },
    d => { d.primary.phase = 'cold' },
    d => { d.primary.peakBytes = 0 },
    d => { d.primary.ms = NaN },
    d => { d.primary.subprocesses = 0 },
    d => { d.primary.exit = 2 },
    d => { d.primary.exit = 0 },
    d => { d.primary.reportSha256 = 'b'.repeat(64) }
  ]) {
    const data = pair()
    change(data)
    assert.throws(() => score(data))
  }
})
