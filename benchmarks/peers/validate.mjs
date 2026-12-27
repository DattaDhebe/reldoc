import assert from 'node:assert/strict'

const profiles = ['arm64-ar', 'arm64-en-fr', 'armv7-es', 'x86_64-ja']
const versions = ['good', 'broken', 'fixed', 'growth']
const flutter = ['localsend.apk', 'app.apk', 'engine.apk', 'both.apk']
const voice = 'lib/armeabi-v7a/libvoice.so'
const app = 'lib/arm64-v8a/libapp.so'
const engine = 'lib/arm64-v8a/libflutter.so'

export function validateArchives (data, archives) {
  const pairs = [...data.aab, ...data.flutter]
  assert.equal(archives.length, pairs.length)
  for (const [index, row] of pairs.entries()) {
    const { origin, name, baseline, candidate, missing, exit } = archives[index]
    assert.equal(origin, row.build ? 'good.aab' : 'localsend.apk')
    assert.equal(name, row.build ? row.build + '.aab' : row.file)
    assert.equal(baseline, data.artifacts[origin])
    assert.equal(candidate, data.artifacts[name])
    assert.equal(exit, missing.length ? 1 : 0)
    assert.deepEqual(missing, row.diffuse.removed)
  }
}

export function median (samples) {
  assert.equal(samples.length, 12)
  assert(samples.every(ms => Number.isFinite(ms) && ms > 0))
  const sorted = samples.toSorted((a, b) => a - b)
  return (sorted[5] + sorted[6]) / 2
}

export function validate (data) {
  assert.equal(data.schema, 1)
  assert.equal(data.tools.bundletool, '1.18.3')
  assert.equal(data.tools.diffuse, '0.3.0')
  assert.match(data.tools.apkeditor, /^APKEditor version 1\.4\.9,/)
  assert.match(data.host.executableSha256, /^[a-f0-9]{64}$/)
  const artifacts = [...versions.map(v => v + '.aab'), ...flutter]
  assert.deepEqual(Object.keys(data.artifacts).sort(), artifacts.sort())
  for (const hash of Object.values(data.artifacts)) assert.match(hash, /^[a-f0-9]{64}$/)
  assert.equal(new Set(Object.values(data.artifacts)).size, 8)
  assert.equal(data.artifacts['localsend.apk'], '2c7f5fd4872da25115bb8e5e62f92de94dda47b0f249ff387ac667b13871dc3e')
  assert.deepEqual(data.devices.map(r => [r.profile, r.build]), profiles.flatMap(p => versions.map(v => [p, v])))
  for (const row of data.devices) {
    const { bundletool, reldoc, apkeditor, profile, build, path } = row
    const abi = profile.startsWith('arm64') ? 'arm64-v8a' : profile === 'armv7-es' ? 'armeabi-v7a' : 'x86_64'
    assert.equal(path, 'lib/' + abi + '/libvoice.so')
    assert.deepEqual(reldoc, bundletool, build + ' ' + profile)
    assert(bundletool.min > 0 && bundletool.max >= bundletool.min && bundletool.splits.length > 0)
    assert.equal(reldoc.present, !(build === 'broken' && profile === 'armv7-es'))
    assert(apkeditor.includes('lib/' + abi + '/libanchor.so'))
    assert.equal(apkeditor.includes(path), reldoc.present)
  }
  const upper = (profile, build) => data.devices.find(d => d.profile === profile && d.build === build).reldoc.max
  const delta = p => upper(p, 'growth') - upper(p, 'good')
  assert.equal(data.release.budget, delta('arm64-ar') - 1)
  assert.deepEqual(data.release.overBudget, profiles.filter(p => delta(p) > data.release.budget))
  assert.deepEqual(data.release.overBudget, ['arm64-ar', 'arm64-en-fr'])
  assert.deepEqual(data.release.resolved, ['armv7-es'])

  assert.deepEqual(data.aab.map(row => row.build), versions.slice(1))
  for (const { build, diffuse, missing } of data.aab) {
    assert.deepEqual(diffuse.removed, build === 'broken' ? [voice] : [])
    assert.deepEqual(missing, diffuse.removed.map(path => 'base/' + path))
    assert.deepEqual(diffuse.added, [])
  }
  assert.deepEqual(data.flutter.map(row => row.file), flutter)
  for (const [index, row] of data.flutter.entries()) {
    const { apkeditor, diffuse, exit, missing, present } = row
    assert(apkeditor.includes('lib/arm64-v8a/librhttp.so'))
    assert.deepEqual(missing, [[], [app], [engine], [app, engine]][index])
    assert.deepEqual(missing, diffuse.removed)
    assert.deepEqual(diffuse.added, [])
    assert.deepEqual(present, [app, engine].filter(path => apkeditor.includes(path)))
    assert.deepEqual([...present, ...missing].sort(), [app, engine])
    assert.equal(exit, index === 0 ? 0 : 1)
  }

  const latencyMs = {}
  for (const type of ['aab', 'apk']) {
    const times = data.latencyMs[type]
    latencyMs[type] = { reldoc: median(times.reldoc), diffuse: median(times.diffuse) }
  }
  return {
    bundletool: data.devices.length,
    diffuse: data.aab.length + data.flutter.length,
    apkeditor: data.devices.length + data.flutter.length * 2,
    latencyMs
  }
}
