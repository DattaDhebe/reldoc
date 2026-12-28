// Recreate the read-only text used in the NVDA walkthrough. This script
// checks only CLI output. It neither starts nor emulates a screen reader.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

const [binary, expected] = process.argv.slice(2)
const exe = binary ? resolve(binary) : 'reldoc'
const workspace = mkdtempSync(join(tmpdir(), 'reldoc-reader-'))

function run (cwd, args, status) {
  const result = spawnSync(exe, args, { cwd, encoding: 'utf8', timeout: 30000, windowsHide: true })
  if (result.error) throw result.error
  assert.equal(result.status, status, args[0] + ' exit code ' + result.status + ' (expected ' + status + ')')
  return result.stdout.split(/\r?\n/).filter(line => line.trim())
}

try {
  run(workspace, ['demo', '--out', 'demo'], 0)
  const cwd = join(workspace, 'demo')
  const rows = []
  for (const lang of ['en', 'es', 'ar']) {
    const args = ['--policy', 'policy.json', '--format', 'summary', '--locale', lang]
    const before = run(cwd, ['compare', 'good.apk', 'broken.apk', ...args], 1)
    const after = run(cwd, ['verify', 'good.apk', 'broken.apk', 'fixed.apk', ...args], 0)
    const repair = before.find(line => line.includes('NATIVE_MISSING'))
    assert.ok(repair?.includes('lib/armeabi-v7a/libvoice.so'), lang + ' missing repair')
    assert.ok(after[3] && after[3].match(/[0-9]+/g)?.join() === '1,0,0,0', lang + ' unexpected resolution counts')
    for (const [id, line] of Object.entries({ compare: before[0], repair, verify: after[0], resolved: after[3] })) {
      rows.push(lang + '.' + id + '\t' + line)
    }
  }
  const content = rows.join('\n')
  const digest = createHash('sha256').update(content).digest('hex')
  console.log(content)
  console.error('12 selected lines, SHA-256', digest)
  if (expected) assert.equal(digest, expected.toLowerCase(), 'CLI lines differ from the recorded test input')
} finally {
  rmSync(workspace, { recursive: true, force: true })
}
