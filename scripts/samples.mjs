// Regenerate the versioned schema snapshots and demo reports from the release CLI.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync, mkdirSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { tmpdir } from 'node:os'
const bin = resolve(process.argv[2] || ('target/release/reldoc' + (process.platform === 'win32' ? '.exe' : '')))
const check = process.argv[3] === '--check'
const dir = mkdtempSync(join(tmpdir(), 'reldoc-output-'))
function run (args, expected = 0) {
  const r = spawnSync(bin, args, { cwd: dir, encoding: 'utf8' })
  if (r.error) throw r.error
  assert.equal(r.status, expected, r.stderr)
  return r.stdout.replaceAll('\r\n', '\n')
}
function emit (path, content) {
  if (check) assert.equal(readFileSync(path, 'utf8').replaceAll('\r\n', '\n'), content, 'Stale ' + path)
  else writeFileSync(path, content)
}
try {
  if (!check) for (const folder of ['schemas/v1', 'examples/output']) mkdirSync(folder, { recursive: true })
  for (const name of ['policy', 'device', 'ownership', 'inspect', 'report', 'mcp', 'doctor']) {
    emit('schemas/v1/' + name + '.json', run(['schema', name]))
  }
  run(['demo', '--out', '.'])
  const pair = ['good.apk', 'broken.apk']
  const policy = ['--policy', 'policy.json', '--format']
  emit('examples/output/compare.json', run(['compare', ...pair, ...policy, 'json'], 1))
  emit('examples/output/verify-es.md', run(['verify', ...pair, 'fixed.apk', ...policy, 'markdown', '--locale', 'es-MX']))
  emit('examples/output/verify-ar.md', run(['verify', ...pair, 'fixed.apk', ...policy, 'markdown', '--locale', 'ar-EG']))
  console.log(check ? 'Published schemas and sample reports match.' : 'Regenerated schemas and sample reports.')
} finally {
  rmSync(dir, { recursive: true, force: true })
}
