// Exercise failure/recovery on the same file paths using both release binaries.
// Run only with the public Android sample built from examples/android/Build.java.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

const [original, candidate, source] = process.argv.slice(2)
assert.ok(source && process.env.RELDOC_BUNDLETOOL, 'Supply BEFORE AFTER SAMPLE_DIR and the pinned jar')
const bins = [original, candidate].map(file => resolve(file))
const root = mkdtempSync(join(tmpdir(), 'reldoc-parity-'))
const jar = join(root, 'tool.jar')
const put = (name, json) => writeFileSync(join(root, name), JSON.stringify(json))
const use = file => copyFileSync(join(source, file), join(root, 'candidate.aab'))
const policy = JSON.parse(readFileSync('examples/android/policy.json', 'utf8'))
const arm = JSON.parse(readFileSync('examples/devices/armv7-es.json', 'utf8'))
const other = JSON.parse(readFileSync('examples/devices/arm64-ar.json', 'utf8'))

function compare (scenario, exit, extra = []) {
  const results = bins.map(bin => {
    const r = spawnSync(bin, ['compare', 'good.aab', 'candidate.aab', '--devices', 'devices',
      '--policy', 'policy.json', '--format', 'json', '--bundletool', jar, ...extra],
    { cwd: root, timeout: 620000, encoding: 'utf8' })
    if (r.error) throw r.error
    assert.equal(r.status, exit, scenario + ' exit ' + r.status)
    const report = JSON.parse(r.stdout)
    assert.equal(report.exit_code, exit)
    return report
  })
  assert.deepEqual(results[1], results[0], scenario + ' parity')
  console.log(scenario, 'exit', exit, 'identical JSON')
  return results[0].comparison
}

try {
  mkdirSync(join(root, 'devices'))
  copyFileSync(join(source, 'good.aab'), join(root, 'good.aab'))
  copyFileSync(process.env.RELDOC_BUNDLETOOL, jar)
  use('broken.aab')
  put('devices/a.json', arm)
  put('devices/b.json', { ...other, supportedAbis: ['custom-device', 'arm64-v8a'] })
  put('devices/c.json', other)
  put('policy.json', { ...policy, required_profiles: ['a', 'b', 'c'] })
  const mixed = compare('rejected middle profile', 2)
  assert.ok(mixed.findings.some(f => f.id === 'NATIVE_MISSING' && f.profile === 'a'))
  assert.ok(mixed.findings.some(f => f.id === 'EVIDENCE_MISSING' && f.profile === 'b'))
  assert.deepEqual(mixed.devices[1].candidate.splits, [])
  assert.equal(mixed.devices[2].candidate.status, 'supported')
  put('devices/b.json', { ...other, supportedAbis: ['arm64-v8a', 'armeabi-v7a'] })
  const restored = compare('changed ABI preference', 1)
  assert.equal(restored.devices[1].candidate.abi, 'arm64-v8a')
  assert.deepEqual(restored.errors, [])
  put('policy.json', { ...policy, libraries: policy.libraries.map(lib => ({ ...lib, required: false })) })
  assert.equal(compare('optional library', 0).findings[0].severity, 'warning')
  compare('strict warnings', 1, ['--deny-warnings'])
  use('fixed.aab')
  assert.deepEqual(compare('new artifact at same path', 0, ['--deny-warnings']).findings, [])
  writeFileSync(jar, 'unapproved bundletool bytes')
  assert.ok(compare('changed tool at same path', 2).errors.length)
} finally {
  rmSync(root, { recursive: true, force: true })
}
