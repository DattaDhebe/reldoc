// https://github.com/JakeWharton/diffuse/releases/download/0.3.0/diffuse-0.3.0.zip
// SHA-256 from https://github.com/JakeWharton/homebrew-repo/blob/master/Formula/diffuse.rb
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { dirname, extname, join, resolve } from 'node:path'

const release = 'diffuse-0.3.0'
const sha256 = 'e297903f8db124e3edb9afe5a92564475b166a7a0acd41ee9e0de745fd772eb3'

export function withDiffuse(work, run) {
  const executable = process.env.RELDOC_JAVA || 'java'
  const java = /[\\/]/.test(executable) ? resolve(executable) : executable
  const zip = resolve(process.env.RELDOC_DIFFUSE_ZIP || '.reldoc/peer-diffuse/' + release + '.zip')
  assert.equal(createHash('sha256').update(readFileSync(zip)).digest('hex'), sha256,
    'Unexpected SHA-256 for ' + zip)
  const dir = mkdtempSync(join(work, 'diffuse-'))
  const options = { cwd: dir, windowsHide: true, timeout: 120_000, stdio: 'pipe' }
  try {
    execFileSync(join(dirname(java), 'jar'), ['xf', zip, release + '/lib/'], options)
    return run((baseline, candidate) => compare(java, options, baseline, candidate))
  } finally {
    rmSync(dir, { recursive: true, force: true })
  }
}

function compare(java, options, baseline, candidate) {
  const type = extname(baseline).slice(1).toLowerCase()
  assert(['apk', 'aab'].includes(type) && extname(candidate).toLowerCase() === '.' + type,
    'Diffuse expects two APKs or two AABs')
  const args = [
    '-Xmx768m', '-Dfile.encoding=UTF-8', '-cp', release + '/lib/*',
    'com.jakewharton.diffuse.Diffuse', 'diff', '--' + type, resolve(baseline), resolve(candidate),
  ]
  const start = performance.now()
  const text = execFileSync(java, args, { ...options, encoding: 'utf8', maxBuffer: 16 * 1024 * 1024 })
  const ms = performance.now() - start

  // The fixtures have a single base module. Diffuse prints module-relative
  // paths for AABs and omits the detail table for identical APKs.
  const recognized = type === 'aab'
    ? /^==== +base +====\s*$/m.test(text) && /│ +\(total\)/.test(text)
    : /^ +APK +│ +old +│/m.test(text) && /^ +total +│/m.test(text)
  assert(recognized, 'Unrecognized Diffuse ' + type + ' report')
  const removed = [], added = []
  for (const [, sign, path] of text.matchAll(/│ +([+-]) (lib\/[^/\r\n]+\/[^/\r\n]+\.so) *$/gm)) {
    (sign === '-' ? removed : added).push(path)
  }
  return { removed: removed.sort(), added: added.sort(), ms }
}
