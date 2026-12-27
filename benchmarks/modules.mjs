// Supplemental, hand-labelled archive-only AAB checks. These are kept
// separate from both the main blinded APK corpus and real split delivery.
export function moduleCases () {
  const rows = []
  for (const abi of ['arm64-v8a', 'armeabi-v7a', 'x86_64']) {
    const lib = 'lib/' + abi + '/libcodec.so'
    const anchor = 'base/lib/' + abi + '/libanchor.so'
    const build = (mode, locations) => ({
      minSdk: 23, modules: { base: 'install-time', audio: mode },
      files: [anchor, ...locations.map(m => m + '/' + lib)]
    })
    const ok = build('install-time', ['audio'])
    const wrong = build('install-time', ['base'])
    const both = build('install-time', ['audio', 'base'])
    const missing = 'NATIVE_MISSING:audio:' + lib
    const baseMissing = 'NATIVE_MISSING:base:' + lib
    const audio = { module: 'audio', name: 'libcodec.so', required: true }
    const base = { ...audio, module: 'base' }
    const add = (tag, baseline, candidate, libraries, exit, blockers, extra = {}) => {
      rows.push({
        id: 'module-' + abi + '-' + tag, family: 'module-scope',
        baseline, candidate, policy: { schema_version: 1, libraries },
        expect: { exit, blockers }, ...extra
      })
    }
    add('present', ok, both, [audio], 0, [])
    add('wrong-module', ok, wrong, [audio], 1, [missing])
    add('both-removed', both, build('install-time', []), [base, audio], 1, [baseMissing, missing])
    add('restore', both, wrong, [audio, base], 1, [baseMissing], {
      fix: ok, expect: { exit: 1, blockers: [baseMissing], initial: [missing] }
    })
    for (const mode of ['conditional', 'on-demand']) {
      const unknown = build(mode, ['audio'])
      add(mode, ok, unknown, [audio], 2, [])
      add(mode + '-and-blocker', both, unknown, [audio, base], 2, [baseMissing])
      add(mode + '-unverified', ok, wrong, [audio], 2, [], {
        fix: unknown, expect: { exit: 2, blockers: [], initial: [missing] }
      })
      add(mode + '-optional', ok, unknown, [{ ...audio, required: false }], 2, [])
      add(mode + '-baseline', unknown, ok, [audio], 2, [])
      add(mode + '-baseline-and-blocker', unknown, wrong, [audio], 2, [missing])
      add(mode + '-unrelated', unknown, unknown, [{ ...base, name: 'libanchor.so' }], 0, [])
      const optional = { ...audio, required: false }
      add(mode + '-promoted', ok, unknown, [optional], 2, [], {
        policy: { schema_version: 1, libraries: [optional], deny_warnings: true }
      })
    }
  }
  return rows
}
