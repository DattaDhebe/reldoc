// Interpret only CLI output and the supplied inputs. Expected decisions and
// labelled finding sets are never arguments to the interpreter.
import assert from 'node:assert/strict'
import { isDeepStrictEqual as equal } from 'node:util'

export function observe ({ id, device, policy, baseline, candidate, fix, fault, reference, hashes }, { status, stdout, stderr }) {
  assert([0, 1, 2].includes(status), id + ' abnormal termination')
  const issues = []
  const check = (ok, detail) => { if (!ok) issues.push(detail) }
  const result = { id, exit: status, blockers: [], issues }
  if (fix) result.initial = []
  const malformed = !!fault && fault !== 'missing-java'
  if (!stdout.trim()) {
    assert(status === 2 && stderr.trim(), id + ' missing report and diagnostic')
    check(malformed, 'missing report')
    result.rejected = true
    return result
  }
  const report = JSON.parse(stdout)
  check(!malformed, 'invalid input accepted')
  check(report.schema_version === 1 && report.exit_code === status &&
    report.status === ['pass', 'fail', 'incomplete'][status], 'status or schema mismatch')
  check(!!fix === !!report.verification, 'wrong operation')
  check(report.deny_warnings === !!policy.deny_warnings, 'warning policy mismatch')
  for (const [role, hash] of Object.entries(hashes)) {
    check(report[role]?.sha256 === hash, role + ' input digest mismatch')
  }

  let unknown = false
  const inputs = { baseline, candidate, fix }
  const measured = {}
  function stage (comparison, role) {
    const { errors, devices, libraries, findings } = comparison
    assert.equal(devices.length, 1, id + ' device count')
    const [d] = devices
    const profile = device ? 'profile' : d.candidate.abi
    check(d.profile === profile, 'device name mismatch')
    if (device) check(d.sdk_version === device.sdkVersion && equal(d.supported_abis, device.supportedAbis),
      'device specification mismatch')
    check(d.max_download_growth_bytes === (policy.max_download_growth_bytes ?? null), 'budget mismatch')
    check(policy.max_download_growth_bytes == null ? d.budget === 'not_configured' :
      ['unknown', 'pass', 'fail', 'not_applicable'].includes(d.budget), 'invalid budget verdict')
    unknown ||= errors.length !== 0 || d.budget === 'unknown'
    const abi = d.candidate.abi
    const rules = (policy.libraries ?? []).filter(r => !r.abis?.length || r.abis.includes(abi))
    const paths = rules.map(r => r.module + ':lib/' + abi + '/' + r.name)
    if (policy.flutter) {
      for (const name of ['libapp.so', 'libflutter.so']) paths.push('base:lib/' + abi + '/' + name)
    }
    if (['supported', 'archive_only'].includes(d.candidate.status)) {
      check(equal(paths.sort(), libraries.map(l => l.module + ':' + l.path).sort()), 'incomplete library coverage')
    }
    for (const lib of libraries) {
      check(lib.profile === profile && lib.abi === abi, 'library profile or ABI mismatch')
      check(['present', 'missing', 'unknown', 'different_abi', 'unsupported'].includes(lib.baseline) &&
        ['present', 'missing', 'unknown'].includes(lib.candidate), 'invalid library observation')
      unknown ||= lib.baseline === 'unknown' || lib.candidate === 'unknown'
    }
    for (const side of ['baseline', 'candidate']) {
      const observation = d[side]
      const key = side === 'baseline' ? side : role
      const input = inputs[key]
      if (device && input && typeof input !== 'string') {
        const abis = new Set(input.files.map(path => path.split('/')[1]))
        const match = device.supportedAbis.find(a => !abis.size || abis.has(a))
        const supported = !!match && device.sdkVersion >= input.minSdk
        check(observation.status === (supported ? 'supported' : 'unsupported'), key + ' support mismatch')
        if (supported) check(observation.abi === match, key + ' ABI mismatch')
      } else if (device) {
        check(['supported', 'unknown'].includes(observation.status), 'unexpected real device status')
      } else {
        check(observation.status === 'archive_only', 'archive mode mismatch')
      }
      unknown ||= observation.status === 'unknown'
      if (observation.status === 'supported') {
        unknown ||= !!observation.reason || !observation.splits.length ||
          (report[key].kind === 'aab' && !observation.download)
      }
      const ref = reference?.[key]
      if (!ref) continue
      check(observation.status === 'supported' && observation.abi === device.supportedAbis[0], 'reference support mismatch')
      const native = ref.libraries ?? Object.values(ref.splits).flat()
      if (ref.splits) {
        check(equal(observation.splits.toSorted(), Object.keys(ref.splits).sort()), key + ' split mismatch')
        check(equal(observation.download, { min: ref.min, max: ref.max }), key + ' size mismatch')
      }
      for (const l of libraries) {
        check(l[side] === (native.includes(l.path) ? 'present' : 'missing'), key + ' path mismatch')
      }
      measured[key] = {
        abi: observation.abi, splits: observation.splits, download: observation.download,
        checked: Object.fromEntries(libraries.map(l => [l.path, l[side]]))
      }
    }
    if (reference?.[role]?.splits) {
      check(d.download_delta === reference[role].max - reference.baseline.max, role + ' delta mismatch')
    }
    const blockers = []
    for (const f of findings) {
      check(f.profile === profile, 'finding profile mismatch')
      check(f.severity === (f.id === 'EVIDENCE_MISSING' ? 'unknown' :
        f.id === 'NATIVE_OPTIONAL' ? 'warning' : 'error'), 'severity mismatch')
      unknown ||= f.severity === 'unknown' || f.id === 'EVIDENCE_MISSING'
      if (!(f.severity === 'error' || (policy.deny_warnings && f.severity === 'warning'))) continue
      const native = f.id.startsWith('NATIVE_')
      if (f.id === 'SUPPORT_LOST') {
        const previous = report.comparison.devices[0].candidate
        check(d.candidate.status === 'unsupported' && (d.baseline.status === 'supported' ||
          (role === 'fix' && previous.status === 'supported')), 'unsupported support-loss claim')
      }
      if (native) check(f.abi === abi && f.path.startsWith('lib/' + abi + '/'), 'finding ABI mismatch')
      blockers.push(native ? [f.id, f.module, f.path].join(':') : f.id)
    }
    return blockers.sort()
  }
  const first = stage(report.comparison, 'candidate')
  if (report.verification) {
    result.initial = first
    result.blockers = stage(report.verification.comparison, 'fix')
    if (!result.blockers.includes('SUPPORT_LOST')) {
      unknown ||= report.verification.changes.some(r => r.state === 'unverified')
    }
  } else result.blockers = first
  check((status === 2) === unknown, 'incomplete evidence and verdict disagree')
  check(status === 2 || (status === 1) === (result.blockers.length > 0), 'verdict and blockers disagree')
  if (reference) {
    result.delivery = { hashes, reference, measured, budget: policy.max_download_growth_bytes ?? null }
  }
  return result
}
