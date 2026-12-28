// Reduce a CLI report to comparable observations. No expected findings or exits
// enter this function. Validate the reported inputs against the independent facts.
import assert from 'node:assert/strict'

export function observe (c, device, { facts, apks }, exit, report) {
  const prediction = { id: c.id, exit, blockers: [], changes: [], observations: {} }
  try {
    assert.ok([0, 1, 2].includes(exit))
    assert.equal(report.schema_version, 1)
    assert.equal(report.exit_code, exit)
    assert.equal(report.status, ['pass', 'fail', 'incomplete'][exit])
    assert.equal(report.deny_warnings, false)
    assert.equal(!!report.verification, !!c.fix)
    const identity = ({ id, profile, module, path }) => ({ id, profile, module, path })
    const stages = ['candidate']
    if (c.fix) stages.push('fix')
    for (const role of ['baseline', ...stages]) {
      const apk = facts[c[role]]
      const input = report[role]
      assert.equal(input.kind, 'apk')
      assert.equal(input.sha256, apks[c[role]])
      assert.equal(input.package, apk.package)
      assert.equal(input.version_code, apk.versionCode)
      assert.equal(input.min_sdk, apk.minSdk)
      assert.deepEqual(input.abis.toSorted(), apk.abis)
    }
    for (const stage of stages) {
      const comparison = (stage === 'candidate' ? report : report.verification).comparison
      const { devices, findings, libraries, errors } = comparison
      assert.equal(devices.length, 1)
      const [d] = devices
      assert.equal(d.profile, c.profile)
      if (c.missingProfile) {
        assert.equal(exit, 2)
        assert.equal(d.baseline.status, 'unknown')
        assert.equal(d.candidate.status, 'unknown')
        assert.ok(errors.length)
        assert.ok(findings.some(f => f.id === 'EVIDENCE_MISSING' && f.profile === c.profile && f.severity === 'unknown'))
      } else {
        assert.equal(errors.length, 0)
        assert.equal(d.sdk_version, device.sdkVersion)
        assert.equal(d.screen_density, device.screenDensity)
        assert.deepEqual(d.supported_abis, device.supportedAbis)
        assert.deepEqual(d.supported_locales, device.supportedLocales)
      }
      for (const side of ['baseline', 'candidate']) {
        const role = side === 'baseline' ? side : stage
        const apk = facts[c[role]]
        const { status, abi } = d[side]
        if (!c.missingProfile) {
          const match = device.supportedAbis.find(a => !apk.abis.length || apk.abis.includes(a))
          const supported = match && device.sdkVersion >= apk.minSdk
          assert.equal(status, supported ? 'supported' : 'unsupported')
          if (supported) assert.equal(abi, match)
          for (const item of libraries) {
            assert.equal(item.module, 'base')
            assert.equal(item.profile, c.profile)
            assert.equal(item.abi, d.candidate.abi)
            assert.equal(item[side], supported ? (apk.libraries.includes(item.path) ? 'present' : 'missing') : 'unsupported')
          }
        }
        prediction.observations[role] = { status, abi: abi ?? null }
      }
      const names = (c.policy.libraries ?? []).map(r => r.name)
      if (c.policy.flutter) names.push('libapp.so', 'libflutter.so')
      const paths = d.candidate.status === 'supported' ? names.map(n => 'lib/' + d.candidate.abi + '/' + n) : []
      assert.deepEqual(libraries.map(l => l.path).sort(), paths.sort())
      for (const f of findings) {
        assert.equal(f.profile, c.profile)
        if (f.severity === 'error') prediction.blockers.push({ stage, ...identity(f) })
        else assert.ok(c.missingProfile && f.severity === 'unknown')
      }
    }
    if (c.fix) {
      prediction.changes = report.verification.changes.map(({ finding, state }) => ({ ...identity(finding), state }))
    }
  } catch (error) {
    prediction.invalid = error.message.slice(0, 400)
  }
  return prediction
}
