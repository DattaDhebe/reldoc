// Fresh Android sample, pinned Flutter inputs and direct bundletool API results.
// No v1 predictions are used to compute the comparison.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { realCases } from '../real.mjs'
import { digest } from '../corpus.mjs'

function invoke (bin, args, exit) {
  const run = spawnSync(bin, [...args, '--format', 'json'], {
    encoding: 'utf8', windowsHide: true, timeout: 600000, maxBuffer: 4 * 1024 * 1024
  })
  if (run.error) throw run.error
  assert.equal(run.status, exit, run.stderr || 'Unexpected RelDoc exit for ' + args[0])
  const report = JSON.parse(run.stdout)
  assert.equal(report.exit_code, exit)
  assert.equal(report.status, exit ? 'fail' : 'pass')
  assert.deepEqual(report.comparison.errors, [])
  if (report.verification) assert.deepEqual(report.verification.comparison.errors, [])
  return report
}

export function collect (dir) {
  const bin = resolve(process.env.CARGO_TARGET_DIR || 'target', 'release',
    process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
  const sha = digest(readFileSync(bin))
  console.log('Building four AABs, selecting APK sets with bundletool and preparing LocalSend copies')
  const rows = realCases(dir)
  const android = join(dir, 'android')
  const bundle = name => join(android, name + '.aab')
  const sample = name => readFileSync(bundle(name))
  const deviceArgs = ['--devices', 'examples/devices', '--policy']
  console.log('Checking original, broken and restored deliveries')
  const verify = invoke(bin, ['verify', bundle('good'), bundle('broken'), bundle('fixed'),
    ...deviceArgs, 'examples/android/policy.json'], 0)
  const threshold = rows.find(r => r.id === 'aab-growth-over-arm64-ar').policy
  const policy = join(dir, 'budget.json')
  writeFileSync(policy, JSON.stringify(threshold))
  console.log('Checking download growth')
  const growth = invoke(bin, ['compare', bundle('good'), bundle('growth'), ...deviceArgs, policy], 1)
  const comparisons = {
    broken: verify.comparison, fixed: verify.verification.comparison, growth: growth.comparison
  }
  const identities = {
    good: verify.baseline, broken: verify.candidate, fixed: verify.fix, growth: growth.candidate
  }
  assert.equal(growth.baseline.sha256, verify.baseline.sha256)
  const artifacts = {}
  for (const [name, id] of Object.entries(identities)) {
    const bytes = sample(name)
    assert.equal(id.sha256, digest(bytes))
    assert.equal(id.bytes, bytes.length)
    artifacts[name + '.aab'] = id.sha256
  }
  const profiles = rows.filter(r => r.family === 'aab-verify').map(r => r.id.slice('aab-verify-'.length))
  assert.equal(profiles.length, 4)
  const devices = []
  for (const profile of profiles) {
    const refs = rows.find(r => r.id === 'aab-verify-' + profile).reference
    const growthRef = rows.find(r => r.family === 'aab-growth' && r.id.endsWith('-' + profile)).reference
    const sampleRefs = { good: refs.baseline, broken: refs.candidate, fixed: refs.fix, growth: growthRef.candidate }
    for (const [name, ref] of Object.entries(sampleRefs)) {
      const comparison = comparisons[name] ?? comparisons.broken
      const row = comparison.devices.find(d => d.profile === profile)
      const side = name === 'good' ? 'baseline' : 'candidate'
      const observation = row[side]
      assert.equal(observation.status, 'supported')
      const lib = comparison.libraries.find(l => l.profile === profile && l.path.endsWith('/libvoice.so'))
      assert.equal(lib.path, 'lib/' + observation.abi + '/libvoice.so')
      assert(['present', 'missing'].includes(lib[side]))
      devices.push({
        build: name, profile, path: lib.path,
        bundletool: {
          min: ref.min, max: ref.max, splits: Object.keys(ref.splits).sort(),
          present: Object.values(ref.splits).flat().includes(lib.path)
        },
        reldoc: {
          min: observation.download.min, max: observation.download.max,
          splits: observation.splits.toSorted(), present: lib[side] === 'present'
        }
      })
    }
  }
  const aab = Object.entries(comparisons).map(([name, c]) => ({
    build: name, archiveDelta: c.sizes.archive_delta,
    missing: c.findings.filter(f => f.id === 'NATIVE_MISSING').map(f => f.module + '/' + f.path).sort()
  }))
  console.log('Checking the Flutter release and three modified APKs')
  const flutter = rows.filter(r => r.family === 'flutter').map(row => {
    const report = invoke(bin, ['compare', row.baseline, row.candidate, '--flutter',
      '--devices', 'examples/devices/arm64-ar.json'], row.expect.exit)
    const file = row.id === 'localsend-original' ? 'localsend.apk' : row.id.slice('localsend-'.length) + '.apk'
    assert.equal(report.candidate.sha256, digest(readFileSync(row.candidate)))
    artifacts[file] = report.candidate.sha256
    const libs = report.comparison.libraries
    assert.equal(libs.length, 2)
    assert(libs.every(l => ['present', 'missing'].includes(l.candidate)))
    return {
      file, archiveDelta: report.comparison.sizes.archive_delta, exit: report.exit_code,
      missing: report.comparison.findings.filter(f => f.id === 'NATIVE_MISSING').map(f => f.path).sort(),
      present: libs.filter(l => l.candidate === 'present').map(l => l.path).sort()
    }
  })
  assert.equal(sha, digest(readFileSync(bin)))
  return {
    schema: 1, host: { platform: process.platform, arch: process.arch, node: process.version, executableSha256: sha },
    artifacts, devices, aab, flutter, release: {
      budget: threshold.max_download_growth_bytes,
      overBudget: growth.comparison.findings.filter(f => f.id === 'DOWNLOAD_GROWTH').map(f => f.profile).sort(),
      resolved: verify.verification.changes.filter(c => c.state === 'resolved').map(c => c.finding.profile).sort()
    }
  }
}
