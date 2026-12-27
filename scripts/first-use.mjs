// Reproduce the English and Spanish quick starts from an empty working directory.
// The timer covers the five local commands after toolchain and CLI installation.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

const bin = process.env.RELDOC_TEST_BIN ?? resolve(process.env.CARGO_TARGET_DIR || 'target',
  'release', process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
for (const locale of ['en', 'es']) {
  const cwd = mkdtempSync(join(tmpdir(), 'RelDoc 試験 خطط '))
  try {
    const start = performance.now()
    function run (args, status = 0) {
      const result = spawnSync(bin, args, { cwd, encoding: 'utf8', timeout: 60000 })
      if (result.error) throw result.error
      console.log('reldoc', ...args, '=>', result.status)
      assert.equal(result.status, status, result.stderr)
      if (args.includes('--format')) return JSON.parse(result.stdout)
    }
    const language = ['--locale', locale]
    const json = [...language, '--format', 'json']
    const inputs = ['demo/good.apk', 'demo/broken.apk']
    const policy = ['--policy', 'config/android.json', '--devices', 'config/devices', ...json]
    run(['init', '--out', 'config', ...language])
    const setup = run(['doctor', '--mode', 'apk', ...json])
    assert.equal(setup.ready, true)
    assert.equal(setup.locale, locale)
    run(['demo', '--out', 'demo'])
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
  } finally {
    rmSync(cwd, { recursive: true, force: true })
  }
}
