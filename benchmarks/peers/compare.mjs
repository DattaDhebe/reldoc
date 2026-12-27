import assert from 'node:assert/strict'
import { execFileSync, spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { cpus, release } from 'node:os'
import { join, resolve } from 'node:path'
import { digest } from '../corpus.mjs'
import { analyzerVersion, inspectApk } from './apkeditor.mjs'
import { withDiffuse } from './diffuse.mjs'

function relDoc (bin, baseline, candidate) {
  const policy = baseline.endsWith('.apk') ? ['--flutter'] : ['--policy', 'examples/android/policy.json']
  const args = ['compare', baseline, candidate, ...policy, '--format', 'json']
  const start = performance.now()
  const proc = spawnSync(bin, args, { encoding: 'utf8', timeout: 120000, windowsHide: true, maxBuffer: 16 << 20 })
  const ms = performance.now() - start
  if (proc.error) throw proc.error
  assert([0, 1].includes(proc.status), proc.stderr || 'Incomplete archive comparison')
  const report = JSON.parse(proc.stdout)
  assert.equal(report.exit_code, proc.status)
  const { comparison, exit_code: exit, baseline: before, candidate: after } = report
  assert.deepEqual(comparison.errors, [])
  assert(comparison.devices.every(d => d.candidate.status === 'archive_only'))
  const missing = comparison.findings.map(f => {
    assert.equal(f.id, 'NATIVE_MISSING')
    assert.equal(f.module, 'base')
    return f.path
  }).sort()
  assert.equal(exit, missing.length ? 1 : 0)
  return { ms, missing, exit, baseline: before.sha256, candidate: after.sha256 }
}

// Check all seven pairs without device selection. Keep these observations
// separate from the device-aware verdicts and the stopwatch trials.
export function archiveChecks (dir, data) {
  const bin = resolve(process.env.CARGO_TARGET_DIR || 'target', 'release',
    process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
  assert.equal(data.host.executableSha256, digest(readFileSync(bin)))
  const file = name => name === 'localsend.apk' ? join(dir, name) : join(dir, 'android', name)
  return [...data.aab, ...data.flutter].map(row => {
    const origin = row.build ? 'good.aab' : 'localsend.apk'
    const name = row.build ? row.build + '.aab' : row.file
    const { missing, exit, baseline, candidate } = relDoc(bin, file(origin), file(name))
    assert.equal(baseline, data.artifacts[origin])
    assert.equal(candidate, data.artifacts[name])
    return { origin, name, baseline, candidate, missing, exit }
  })
}

function sample (bin, compare, baseline, candidate, expected) {
  const times = { reldoc: [], diffuse: [] }
  // Alternate order, warm up once in each order. Both time the entire
  // command including process startup and output capture, excluding parsing.
  for (let pair = -2; pair < 12; pair++) {
    for (const tool of (pair % 2 ? ['diffuse', 'reldoc'] : ['reldoc', 'diffuse'])) {
      const result = tool === 'reldoc' ? relDoc(bin, baseline, candidate) : compare(baseline, candidate)
      assert.deepEqual(result.removed ?? result.missing, [expected])
      if (result.added) assert.deepEqual(result.added, [])
      if (pair >= 0) times[tool].push(Number(result.ms.toFixed(3)))
    }
  }
  return times
}

export function comparePeers (dir, data) {
  const bin = resolve(process.env.CARGO_TARGET_DIR || 'target', 'release',
    process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
  assert.equal(data.host.executableSha256, digest(readFileSync(bin)))
  const android = join(dir, 'android')
  const file = name => join(name === 'localsend.apk' ? dir : android, name)
  for (const [name, hash] of Object.entries(data.artifacts)) {
    assert.equal(digest(readFileSync(file(name))), hash)
  }
  data.host.cpu = cpus()[0].model.trim()
  data.host.osRelease = release()
  const java = process.env.RELDOC_JAVA || 'java'
  data.host.java = execFileSync(java, ['--version'], { windowsHide: true, encoding: 'utf8' }).split(/\r?\n/)[0]
  data.tools = {
    reldoc: execFileSync(bin, ['--version'], { windowsHide: true, encoding: 'utf8' }).trim(),
    bundletool: execFileSync(java, ['-jar', process.env.RELDOC_BUNDLETOOL, 'version'],
      { windowsHide: true, encoding: 'utf8' }).trim(),
    apkeditor: analyzerVersion(), diffuse: '0.3.0'
  }
  console.log('Listing native paths in each selected set and each Flutter APK with APKEditor')
  for (const row of data.devices) {
    const path = file(row.build + '.apks-' + row.profile)
    row.apkeditor = row.bundletool.splits.flatMap(split => inspectApk(join(path, split)).libraries).sort()
  }
  for (const row of data.flutter) row.apkeditor = inspectApk(file(row.file)).libraries
  withDiffuse(dir, compare => {
    console.log('Comparing seven archive pairs with Diffuse')
    for (const row of [...data.aab, ...data.flutter]) {
      const { removed, added } = row.build
        ? compare(file('good.aab'), file(row.build + '.aab'))
        : compare(file('localsend.apk'), file(row.file))
      row.diffuse = { removed, added }
    }
    console.log('Timing two archive workflows with alternating process order')
    data.latencyMs = {
      aab: sample(bin, compare, file('good.aab'), file('broken.aab'), 'lib/armeabi-v7a/libvoice.so'),
      apk: sample(bin, compare, file('localsend.apk'), file('app.apk'), 'lib/arm64-v8a/libapp.so')
    }
  })
  return data
}
