// Reproduce all three quick starts from empty working directories.
// The timer covers the five local commands after toolchain and CLI installation.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

const bin = process.env.RELDOC_TEST_BIN ?? resolve(process.env.CARGO_TARGET_DIR || 'target',
  'release', process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
for (const locale of ['en', 'es', 'ar']) {
  const cwd = mkdtempSync(join(tmpdir(), 'RelDoc 試験 خطط '))
  try {
    const start = performance.now()
    function run (args, status = 0) {
      const result = spawnSync(bin, args, { cwd, encoding: 'utf8', timeout: 60000 })
      if (result.error) throw result.error
      console.log('reldoc', ...args, '=>', result.status)
      assert.equal(result.status, status, result.stderr)
      const format = args.indexOf('--format')
      if (format >= 0 && args[format + 1] === 'json') return JSON.parse(result.stdout)
      return result.stdout.trim()
    }
    const language = ['--locale', locale]
    const json = [...language, '--format', 'json']
    const inputs = ['demo/good.apk', 'demo/broken.apk']
    const config = ['--policy', 'config/android.json', '--devices', 'config/devices']
    const policy = [...config, ...json]
    run(['init', '--out', 'config', ...language])
    const setup = run(['doctor', '--mode', 'apk', ...json])
    assert.equal(setup.ready, true)
    assert.equal(setup.locale, locale)
    run(['demo', '--out', 'demo', ...language])
    const report = run(['compare', ...inputs, ...policy], 1)
    assert.equal(report.locale, locale)
    assert.equal(report.comparison.devices.length, 4)
    const [issue] = report.comparison.findings
    assert.equal(issue.id, 'NATIVE_MISSING')
    assert.equal(issue.profile, 'armv7-es')
    assert.equal(issue.path, 'lib/armeabi-v7a/libvoice.so')
    const fix = run(['verify', ...inputs, 'demo/fixed.apk', ...policy])
    assert.equal(fix.locale, locale)
    assert.equal(fix.verification.changes[0].state, 'resolved')
    assert.deepEqual(fix.verification.changes[0].finding, issue)
    const ms = Math.round(performance.now() - start)
    console.log(locale, ms, 'ms from init to verified fix. Simulated APKs, no intervention.')

    // Keep the human-facing examples aligned with the machine results. These
    // two extra commands are outside the original five-command timing.
    const compact = [...config, '--format', 'summary', ...language]
    const before = run(['compare', ...inputs, ...compact], report.exit_code)
    const after = run(['verify', ...inputs, 'demo/fixed.apk', ...compact], fix.exit_code)
    for (const text of [before, after]) {
      for (const field of ['id', 'profile', 'path']) assert.ok(text.includes(issue[field]), text)
    }
    assert.ok(after.includes({ en: 'Resolved 1', es: 'Resueltas 1', ar: 'تم حلها 1' }[locale]), after)
    if (locale === 'en') {
      const doc = readFileSync(new URL('../README.md', import.meta.url), 'utf8').replaceAll('\r\n', '\n')
      assert.ok(doc.includes(after.replaceAll('\r\n', '\n')), 'Update the README verification summary')
    } else {
      // Exercise the examples as written without executing Markdown as shell code.
      // Human review of the language and the meaning of each result is separate.
      const doc = readFileSync(new URL('../docs/reviews/' + locale + '.md', import.meta.url), 'utf8')
      const fixture = doc.match(/```json\s+([\s\S]*?)```/)[1]
      assert.deepEqual(JSON.parse(fixture), {
        schema_version: 1,
        required_profiles: ['armv7-es', 'arm64-ar'],
        libraries: [{ module: 'base', name: 'libvoice.so', required: true }]
      })
      writeFileSync(join(cwd, 'revision.json'), fixture)
      const review = (devices, expected) => {
        const action = expected === 0 ? ['verify', ...inputs, 'demo/fixed.apk'] : ['compare', ...inputs]
        const args = [...action, '--policy', 'revision.json', '--devices', devices,
          '--locale', locale === 'es' ? 'es-MX' : 'ar-EG', '--format', 'json']
        assert.ok(doc.includes('reldoc ' + args.join(' ')), 'Check the reviewer instructions for ' + locale)
        const result = run(args, expected)
        assert.equal(result.exit_code, expected)
        assert.equal(result.locale, locale)
        return result
      }
      const partial = review('config/devices/armv7-es.json', 2).comparison
      assert.ok(partial.findings.some(f => f.id === 'EVIDENCE_MISSING' && f.profile === 'arm64-ar'))
      assert.ok(partial.findings.some(f => f.id === issue.id && f.path === issue.path))
      assert.deepEqual(review('config/devices', 1).comparison.findings, [issue])
      assert.equal(review('config/devices', 0).verification.changes[0].state, 'resolved')
    }
  } finally {
    rmSync(cwd, { recursive: true, force: true })
  }
}
