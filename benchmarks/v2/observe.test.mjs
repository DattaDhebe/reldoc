import assert from 'node:assert/strict'
import test from 'node:test'
import { observe } from './observe.mjs'

function example () {
  const c = { id: 'test', baseline: 'a', candidate: 'b', profile: 'arm', policy: {} }
  const device = { sdkVersion: 26, supportedAbis: ['arm64-v8a'], supportedLocales: ['es'], screenDensity: 420 }
  const fact = { package: 'test.app', versionCode: 1, minSdk: 22, abis: [], libraries: [] }
  const source = { apks: { a: 'hash-a', b: 'hash-b' }, facts: { a: fact, b: { ...fact, versionCode: 2 } } }
  const input = { kind: 'apk', package: 'test.app', min_sdk: 22, abis: [] }
  const side = { status: 'supported', abi: 'arm64-v8a' }
  const row = { profile: 'arm', sdk_version: 26, supported_abis: ['arm64-v8a'], supported_locales: ['es'],
    screen_density: 420, baseline: { ...side }, candidate: { ...side } }
  const report = { schema_version: 1, exit_code: 0, status: 'pass', deny_warnings: false,
    baseline: { ...input, version_code: 1, sha256: 'hash-a' },
    candidate: { ...input, version_code: 2, sha256: 'hash-b' },
    comparison: { findings: [], errors: [], devices: [row], libraries: [] } }
  return { c, report, row, measure: () => observe(c, device, source, 0, report) }
}

test('a complete report supplies the ordered device and both build identities', () => {
  const result = example().measure()
  assert.equal(result.invalid, undefined)
  assert.equal(result.observations.candidate.status, 'supported')
  assert.deepEqual(result.changes, [])
})

test('a claimed pass gets no credit for bad inputs, missing observations or contradictions', () => {
  for (const mutate of [
    t => { t.report.exit_code = 1 },
    t => { t.report.baseline.sha256 = 'hash-b' },
    t => { t.report.candidate.version_code = 3 },
    t => { t.report.comparison.errors.push('unavailable') },
    t => { t.row.profile = 'wrong' },
    t => { t.row.supported_locales = ['de'] },
    t => { t.row.candidate.status = 'unknown' },
    t => { t.row.candidate.abi = 'x86' },
    t => { t.c.policy.flutter = true },
    t => { t.c.missingProfile = true },
    t => { t.c.fix = 'a' }
  ]) {
    const t = example()
    mutate(t)
    assert.ok(t.measure().invalid)
  }
})
