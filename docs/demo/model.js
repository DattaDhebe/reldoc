// These fixtures come from the compiled AAB run in docs/evidence/windows-2026-12-27.txt.
// The broken build and the growth build are separate experiments.
export const profiles = [
  { id: 'arm64-ar', cpu: 'ARM64', abi: 'arm64-v8a', locales: ['ar'], sdk: 34, dpi: 420, before: 5729, after: 72125, missing: false },
  { id: 'arm64-en-fr', cpu: 'ARM64', abi: 'arm64-v8a', locales: ['en', 'fr'], sdk: 34, dpi: 420, before: 5729, after: 72125, missing: false },
  { id: 'armv7-es', cpu: 'ARMv7', abi: 'armeabi-v7a', locales: ['es'], sdk: 28, dpi: 320, before: 9253, after: 9253, missing: true },
  { id: 'x86_64-ja', cpu: 'x86-64', abi: 'x86_64', locales: ['ja'], sdk: 34, dpi: 420, before: 5679, after: 5679, missing: false }
]

export const measures = {
  profile: 'armv7-es',
  before: 9253,
  broken: 8807,
  splits: ['base-armeabi_v7a.apk', 'base-master.apk']
}

export const builds = {
  compare: ['good.aab', 'broken.aab'],
  verify: ['good.aab', 'broken.aab', 'fixed.aab'],
  size: ['good.aab', 'growth.aab']
}
export const defaultLimit = 65536
export const requiredLimit = Math.max(...profiles.map(p => p.after - p.before))

export function review (mode, limit = defaultLimit) {
  if (!Object.hasOwn(builds, mode)) throw new Error('Unknown sample')
  if (!Number.isSafeInteger(limit) || limit < 0) throw new RangeError('Use a nonnegative byte count')
  const rows = profiles.map(profile => {
    if (mode === 'size') {
      const delta = profile.after - profile.before
      const pass = delta <= limit
      return { ...profile, pass, delta, state: pass ? 'within' : 'over' }
    }
    const pass = mode === 'verify' || !profile.missing
    const state = profile.missing ? (pass ? 'restored' : 'missing') : 'present'
    return { ...profile, pass, state }
  })
  return { rows, exitCode: rows.every(row => row.pass) ? 0 : 1 }
}

export function cli (mode) {
  const action = mode === 'verify' ? 'verify' : 'compare'
  const files = builds[mode].map(name => 'target/android/' + name).join(' ')
  const policy = mode === 'size' ? 'budget.json' : 'examples/android/policy.json'
  return 'reldoc ' + action + ' ' + files + ' --devices examples/devices --policy ' + policy + ' --format json'
}

export function budgetPolicy (limit) {
  return { schema_version: 1, max_download_growth_bytes: limit }
}

// A compact demo export. It deliberately does not claim the CLI's full report schema.
export function exportDemo (mode, limit = defaultLimit) {
  const { rows, exitCode } = review(mode, limit)
  return {
    type: 'reldoc-demo-summary', source: 'https://github.com/DattaDhebe/reldoc/blob/main/docs/evidence/windows-2026-12-27.txt',
    sample: mode, builds: builds[mode], exit_code: exitCode,
    ...(mode === 'size' ? { policy: budgetPolicy(limit) } : { policy: 'examples/android/policy.json' }),
    profiles: rows.map(({ id, abi, locales, sdk, dpi, pass, state, before, after, delta }) => ({
      id, abi, locales, sdk, dpi, pass, state,
      ...(mode === 'size'
        ? { baseline_bytes: before, growth_build_bytes: after, growth_bytes: delta }
        : { path: 'lib/' + abi + '/libvoice.so', ...(id === measures.profile ? { selected_apks: measures.splits, baseline_bytes: measures.before, broken_build_bytes: measures.broken } : {}) })
    }))
  }
}
