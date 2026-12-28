import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'

const read = file => readFileSync(file, 'utf8')
const digest = bytes => createHash('sha256').update(bytes).digest('hex')
const sizes = [1, 4, 16, 64]
export const cases = [['archive', 0], ...['apk', 'delivery'].flatMap(mode => sizes.map(n => [mode, n]))]
const expected = (mode, profiles) => mode === 'delivery' && profiles !== 16 ? 2 : 4

// Verify the fixture independently of agreement between two RelDoc builds.
// These are the public sample's direct bundletool selections (peers/v1).
const splits = {
  'armeabi-v7a': ['base-armeabi_v7a.apk', 'base-master.apk'],
  'arm64-v8a': ['base-arm64_v8a_2.apk', 'base-master_2.apk'],
  x86_64: ['base-master_2.apk', 'base-x86_64_2.apk']
}
const cycle = [
  ['armeabi-v7a', ['es'], 28, 320],
  ['arm64-v8a', ['ar'], 34, 420],
  ['arm64-v8a', ['en', 'fr'], 34, 420],
  ['x86_64', ['ja'], 34, 420]
]
const archive = ['arm64-v8a', 'armeabi-v7a', 'x86_64']

export function verifyCoverage (mode, profiles, { devices, libraries, findings, errors }) {
  assert.deepEqual(errors, [])
  assert.equal(devices.length, profiles || archive.length)
  assert.equal(libraries.length, devices.length)
  const affected = []
  for (const [i, device] of devices.entries()) {
    const [abi, locales, sdk, density] = profiles ? cycle[i % 4] : [archive[i], [], null, null]
    const profile = profiles ? 'profile-' + String(i).padStart(2, '0') : abi
    assert.equal(device.profile, profile)
    assert.deepEqual(device.supported_abis, [abi])
    assert.deepEqual(device.supported_locales, locales)
    assert.equal(device.sdk_version, sdk)
    assert.equal(device.screen_density, profiles ? density + 10 * Math.floor(i / 4) : null)
    for (const side of [device.baseline, device.candidate]) {
      assert.equal(side.status, profiles ? 'supported' : 'archive_only')
      assert.equal(side.abi, abi)
      assert.deepEqual(side.modules, ['base'])
      assert.deepEqual(side.unknown_modules, [])
      if (mode === 'delivery') {
        assert.deepEqual(side.splits, splits[abi])
        assert.equal(side.tool_version, '1.18.3')
        const { min, max } = side.download
        assert.ok(Number.isSafeInteger(min) && Number.isSafeInteger(max) && min > 0 && max >= min)
      } else {
        assert.deepEqual(side.splits, mode === 'apk' ? ['standalone.apk'] : [])
        assert.equal(side.download, null)
        assert.equal(side.tool_version, null)
      }
    }
    const delta = mode === 'delivery' ? device.candidate.download.max - device.baseline.download.max : null
    assert.equal(device.download_delta, delta)
    const missing = abi === 'armeabi-v7a'
    const library = libraries[i]
    assert.equal(library.profile, profile)
    assert.equal(library.abi, abi)
    assert.equal(library.module, 'base')
    assert.equal(library.path, `lib/${abi}/libvoice.so`)
    assert.equal(library.required, true)
    assert.equal(library.baseline, 'present')
    assert.equal(library.candidate, missing ? 'missing' : 'present')
    if (missing) affected.push(profile)
  }
  assert.deepEqual(findings.map(f => f.profile), affected)
  for (const f of findings) {
    assert.equal(f.id, 'NATIVE_MISSING')
    assert.equal(f.severity, 'error')
    assert.equal(f.abi, 'armeabi-v7a')
    assert.equal(f.module, 'base')
    assert.equal(f.path, 'lib/armeabi-v7a/libvoice.so')
    assert.equal(f.baseline, 'present')
    assert.equal(f.candidate, 'missing')
  }
}

// Preserve ordering, paths, fields and byte values. Exclude no JSON properties.
export function collect (dir) {
  const machine = JSON.parse(read(join(dir, 'machine.json')))
  const samples = read(join(dir, 'samples.jsonl')).trim().split(/\r?\n/).map(line => {
    const row = JSON.parse(line)
    const { mode, profiles, sample } = row
    assert.ok(cases.some(([m, n]) => m === mode && n === profiles) && Number.isInteger(sample))
    const report = JSON.parse(read(join(dir, [mode, profiles, sample].join('-') + '.json')))
    assert.equal(report.exit_code, row.exit)
    assert.equal(report.status, 'fail')
    for (const artifact of [report.baseline, report.candidate]) {
      assert.equal(artifact.kind, mode === 'apk' ? 'apk' : 'aab')
      assert.equal(artifact.simulated, mode === 'apk')
    }
    if (mode !== 'apk') assert.deepEqual([report.baseline.sha256, report.candidate.sha256], machine.aab)
    verifyCoverage(mode, profiles, report.comparison)
    return { ...row, reportSha256: digest(JSON.stringify(report)) }
  })
  return { machine, samples }
}

function median (values) {
  const sorted = values.toSorted((a, b) => a - b)
  const mid = Math.floor(values.length / 2)
  return (sorted[mid] + sorted[sorted.length - 1 - mid]) / 2
}

const hash = /^[0-9a-f]{64}$/
export function score ({ before, after, alternating }) {
  // The release labels in chart.mjs refer specifically to this comparison.
  assert.notEqual(before.machine.binary, after.machine.binary, 'Benchmark binaries must differ')
  const system = ({ binary, version, ...machine }, expectedVersion) => {
    assert.equal(version, expectedVersion, 'Unexpected release for this benchmark')
    assert.match(binary, hash)
    for (const key of ['os', 'arch', 'cpu', 'ramBytes', 'logicalCpus', 'node', 'java', 'jar', 'policy']) assert.ok(machine[key])
    assert.equal(machine.aab.length, 2)
    for (const h of [machine.jar, machine.policy, ...machine.aab]) assert.match(h, hash)
    return machine
  }
  assert.deepEqual(system(before.machine, 'reldoc 0.4.0'), system(after.machine, 'reldoc 0.5.0'),
    'Machine, tool or input changed')
  const count = cases.reduce((n, [mode, profiles]) => n + expected(mode, profiles), 0)
  for (const run of [before, after]) assert.equal(run.samples.length, count)
  const rows = cases.map(([mode, profiles]) => summarize(mode, profiles, before, after))
  const target = rows.find(r => r.mode === 'delivery' && r.profiles === 16)
  const result = { rows, passed: target.reduction >= 0.2 }
  if (alternating) {
    for (const [source, extra] of [[before, alternating.before], [after, alternating.after]]) {
      assert.deepEqual(extra.machine, source.machine)
      assert.equal(extra.samples.length, expected('delivery', 16))
    }
    const primary = before.samples.find(s => s.mode === 'delivery' && s.profiles === 16)
    result.alternating = summarize('delivery', 16, alternating.before, alternating.after, primary.reportSha256)
  }
  return result
}

function summarize (mode, profiles, before, after, reference) {
  const [base, current] = [before, after].map(run => {
    const samples = run.samples.filter(s => s.mode === mode && s.profiles === profiles)
    assert.equal(samples.length, expected(mode, profiles))
    for (const [i, s] of samples.entries()) {
      assert.equal(s.sample, i)
      assert.equal(s.phase, i ? 'warm' : 'cold')
      assert.equal(s.exit, 1, 'Expected confirmed ARMv7 blocker')
      assert.ok(Number.isFinite(s.ms) && s.ms > 0)
      assert.ok(Number.isSafeInteger(s.peakBytes) && s.peakBytes > 0)
      assert.ok(Number.isSafeInteger(s.subprocesses) && s.subprocesses >= (mode === 'delivery' ? 5 : 0))
      assert.match(s.reportSha256, hash)
      reference ??= s.reportSha256
      assert.equal(s.reportSha256, reference, 'Different report for ' + mode + ' ' + profiles)
    }
    return {
      cold: samples[0].ms, warm: median(samples.slice(1).map(s => s.ms)),
      peak: Math.max(...samples.map(s => s.peakBytes)),
      children: median(samples.map(s => s.subprocesses))
    }
  })
  const reduction = (base.warm - current.warm) / base.warm
  return { mode, profiles, base, current, reduction }
}
