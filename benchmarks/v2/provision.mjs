// Explicit network provisioning, never called by the analyzer or offline audit.
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, statSync, linkSync, rmSync, mkdtempSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { promisify } from 'node:util'
import { pathToFileURL } from 'node:url'

export const catalog = JSON.parse(readFileSync(new URL('sources.json', import.meta.url), 'utf8'))
export const cache = resolve('.reldoc/v2/apks')
export const digest = bytes => createHash('sha256').update(bytes).digest('hex')
const curl = promisify(execFile)

export function checkFile (file, spec) {
  assert.equal(statSync(file).size, spec.bytes, 'Wrong size for ' + spec.id)
  assert.equal(digest(readFileSync(file)), spec.sha256, 'SHA-256 mismatch for ' + spec.id)
}

export function validate (p, v) {
  assert.match(v.id, /^[a-z0-9]+-[123]$/)
  assert.match(p.repo, /^[\w.-]+\/[\w.-]+$/)
  assert.match(v.tag, /^v?\d+\.\d+\.\d+$/)
  assert.match(v.sha256, /^[a-f0-9]{64}$/)
  assert.ok(Number.isSafeInteger(v.bytes) && v.bytes > 0 && v.bytes <= 150 * 1024 * 1024)
  const prefix = 'https://github.com/' + p.repo + '/releases/download/' + v.tag + '/'
  assert.ok(v.url.startsWith(prefix))
  assert.match(v.url.slice(prefix.length), /^[\w.-]+\.apk$/)
}

export function originals (projects = catalog.projects) {
  const files = {}
  for (const p of projects) {
    for (const v of p.versions) {
      validate(p, v)
      const file = join(cache, v.id + '.apk')
      checkFile(file, v)
      files[v.id] = file
    }
  }
  return files
}

async function download (p, v) {
  validate(p, v)
  const file = join(cache, v.id + '.apk')
  if (!existsSync(file)) {
    const temp = mkdtempSync(join(cache, '.incoming-'))
    try {
      const incoming = join(temp, 'download')
      await curl('curl', ['-q', '--proto', '=https', '--proto-redir', '=https', '--fail',
        '--location', '--silent', '--show-error', '--max-filesize', String(v.bytes),
        '--retry', '3', '--connect-timeout', '25', '--max-time', '240', '--output', incoming, v.url],
      { windowsHide: true })
      checkFile(incoming, v)
      linkSync(incoming, file)
    } finally {
      rmSync(temp, { recursive: true, force: true })
    }
  }
  checkFile(file, v)
  console.log(v.id, v.tag, v.sha256)
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  assert.equal(process.argv.length, 2, 'Usage: node benchmarks/v2/provision.mjs')
  mkdirSync(cache, { recursive: true })
  const queue = catalog.projects.flatMap(p => p.versions.map(v => [p, v]))
  async function worker () {
    while (queue.length) await download(...queue.shift())
  }
  await Promise.all([worker(), worker(), worker()])
}
