// https://github.com/REAndroid/APKEditor/releases/tag/V1.4.9
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { basename, dirname, resolve } from 'node:path'

const sha256 = 'a9cd40df818845456be6d696de6110c89edf4b0a0580cb83438ed6b25a366e67'
let verifiedJar

function run(args, cwd) {
  const { RELDOC_JAVA = 'java', RELDOC_APKEDITOR } = process.env
  assert(RELDOC_APKEDITOR, 'Set RELDOC_APKEDITOR to APKEditor-1.4.9.jar')
  const jar = resolve(RELDOC_APKEDITOR)
  if (verifiedJar !== jar) {
    assert.equal(createHash('sha256').update(readFileSync(jar)).digest('hex'), sha256,
      'Unexpected SHA-256 for ' + jar)
    verifiedJar = jar
  }
  const proc = spawnSync(RELDOC_JAVA, ['-Dfile.encoding=UTF-8', '-jar', jar, ...args], {
    cwd, encoding: 'utf8', windowsHide: true, timeout: 60_000, maxBuffer: 32 * 1024 * 1024,
  })
  if (proc.error) throw proc.error
  return proc
}

export function analyzerVersion() {
  // APKEditor 1.4.9 reports its version on stderr with exit code 2.
  const { status, stderr } = run(['-version'])
  assert.equal(status, 2, stderr)
  assert.equal(stderr.trim(), 'APKEditor version 1.4.9, ARSCLib version 1.3.9')
  return stderr.trim()
}

export function inspectApk(file) {
  // Windows Java 17 can lose non-ASCII directory names in command-line arguments.
  const args = ['info', '-i', './' + basename(file), '-list-files', '-t', 'json']
  const { status, stdout, stderr } = run(args, dirname(resolve(file)))
  assert.equal(status, 0, stderr || 'APKEditor info failed')
  const result = JSON.parse(stdout)
  const files = result?.[0]?.Files
  assert(Array.isArray(result) && result.length === 1 && Array.isArray(files)
    && files.every(path => typeof path === 'string'), 'Unexpected APKEditor file listing')
  const libraries = files.filter(path => /^lib\/[^/]+\/[^/]+\.so$/.test(path)).sort()
  return { libraries }
}
