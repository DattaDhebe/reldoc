// Node 24, no npm packages. Run at the root of a provisioned checkout.
import { spawnSync } from 'node:child_process'
import { mkdtempSync, rmSync, readFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { createHash } from 'node:crypto'
import assert from 'node:assert/strict'

const args = process.argv.slice(2)
assert.ok(args.length === 0 || (args.length === 1 && args[0] === '--offline'), 'Usage: node scripts/verify.mjs [--offline]')
const offline = args.includes('--offline')
const env = { ...process.env, NO_COLOR: '1' }
if (offline) env.CARGO_NET_OFFLINE = 'true'
function run (cmd, args, expected = 0, capture = false) {
  console.log('>', cmd, ...args)
  const r = spawnSync(cmd, args, { env, encoding: 'utf8', stdio: ['ignore', capture ? 'pipe' : 'inherit', 'inherit'] })
  if (r.error) throw r.error
  assert.equal(r.status, expected, cmd + ' returned unexpected exit status ' + r.status)
  return r.stdout
}

run('rustc', ['-vV'])
run('cargo', ['fmt', '--all', '--', '--check'])
run('cargo', ['clippy', '--locked', '--workspace', '--all-targets', '--all-features', '--', '-D', 'warnings'])
run('cargo', ['test', '--locked', '--workspace', '--all-features'])
run('cargo', ['build', '--locked', '--release'])
const meta = JSON.parse(run('cargo', ['metadata', '--locked', '--no-deps', '--format-version', '1'], 0, true))
const bin = resolve(meta.target_directory, 'release', process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
const version = meta.packages.find(p => p.name === 'reldoc').version
assert.equal(run(bin, ['--version'], 0, true).trim(), 'reldoc ' + version, 'Rebuild RelDoc in a separate Cargo target directory for each checkout')
console.log('SHA-256', createHash('sha256').update(readFileSync(bin)).digest('hex'))
run(process.execPath, ['scripts/samples.mjs', bin, '--check'])
env.RELDOC_TEST_BIN = bin
run(process.execPath, ['scripts/first-use.mjs'])
run(process.execPath, ['--test', 'scripts/ci-example.test.mjs'])
const tmp = mkdtempSync(join(tmpdir(), 'reldoc-'))
try {
  const dir = join(tmp, '試験 builds', 'نسخة ٢')
  const file = name => join(dir, name)
  const pair = [file('good.apk'), file('broken.apk')]
  const flags = ['--policy', file('policy.json'), '--format', 'json']
  run(bin, ['demo', '--out', dir])
  run(bin, ['inspect', pair[0]])
  const compare = () => run(bin, ['compare', ...pair, ...flags], 1, true)
  const first = compare()
  assert.equal(compare(), first)
  const [finding] = JSON.parse(first).comparison.findings
  assert.equal(finding.id, 'NATIVE_MISSING')
  assert.equal(finding.abi, 'armeabi-v7a')
  const fixed = JSON.parse(run(bin, ['verify', ...pair, file('fixed.apk'), ...flags], 0, true))
  assert.equal(fixed.verification.changes[0].state, 'resolved')
  console.log('Offline demo passed. Expected exit codes 0, 1, 0.')
  if (!offline) {
    assert.ok(env.RELDOC_BUNDLETOOL, 'Set RELDOC_BUNDLETOOL per docs/android.md')
    run('cargo', ['test', '--locked', '--test', 'doctor', '--', '--ignored', '--nocapture'])
    run('cargo', ['test', '--locked', '--test', 'android', '--', '--ignored', '--nocapture'])
    env.RELDOC_SAMPLE_DIR = join(tmp, 'sample')
    run(env.RELDOC_JAVA || 'java', ['-cp', env.RELDOC_BUNDLETOOL, 'examples/android/Build.java'])
    run('cargo', ['test', '--locked', '--test', 'mcp', 'j_l_real_bundletool_over_stdio', '--', '--ignored', '--nocapture'])
    if (env.RELDOC_FLUTTER_APK) {
      run('cargo', ['test', '--locked', '--test', 'flutter', '--', '--ignored', '--nocapture'])
    } else {
      console.log('Optional external Flutter APK was not supplied. See docs/verification.md.')
    }
    if (env.RELDOC_GRADLE) {
      run('cargo', ['test', '--locked', '--test', 'ownership', 'real_gradle', '--', '--ignored', '--nocapture'])
    } else {
      console.log('Optional Gradle distribution was not supplied. See docs/ownership.md.')
    }
  } else {
    console.log('Archive and stdio checks only. Run without --offline for the required Android job.')
  }
} finally {
  rmSync(tmp, { recursive: true, force: true })
}
