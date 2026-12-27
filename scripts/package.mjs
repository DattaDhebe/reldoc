// Package a local native build with its exact tracked source and notices.
// Nothing is uploaded. Run from a clean checkout with Git, Node 24 and Cargo.
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'

const run = (program, args) => execFileSync(program, args, { encoding: 'utf8', maxBuffer: 16 << 20 }).trim()
assert.equal(run('git', ['status', '--porcelain']), '', 'Use a clean checkout to package the committed sources')
const host = run('rustc', ['-vV']).match(/^host: (.+)$/m)[1]
const meta = JSON.parse(run('cargo', ['metadata', '--locked', '--format-version', '1']))
const version = meta.packages.find(p => p.id === meta.resolve.root).version
execFileSync('cargo', ['build', '--locked', '--release', '--bin', 'reldoc'], { stdio: 'inherit' })
const executable = join(meta.target_directory, 'release', process.platform === 'win32' ? 'reldoc.exe' : 'reldoc')
assert.equal(run(executable, ['--version']), 'reldoc ' + version)

const deps = new Set(run('cargo', [
  'tree', '--locked', '--target', host, '--edges', 'normal', '--prefix', 'none', '--format', '{p}'
]).split(/\r?\n/).map(line => line.replace(/ \(\*\)$/, '')))
const notices = []
for (const pkg of meta.packages) {
  const name = pkg.name + ' v' + pkg.version
  if (!pkg.source || !deps.has(name)) continue
  // The winapi import libraries ship under the parent project's licenses.
  const source = /^winapi-.*-pc-windows-gnu$/.test(pkg.name) ? meta.packages.find(p => p.name === 'winapi') : pkg
  const root = dirname(source.manifest_path)
  const files = readdirSync(root).sort().filter(f => /^(licen[cs]e|copyright|notice|copying|unlicense)/i.test(f) && statSync(join(root, f)).isFile())
  assert.ok(files.length > 0, 'Review missing notice files for ' + name)
  const texts = files.map(f => readFileSync(join(root, f), 'utf8').replaceAll('\r\n', '\n'))
  notices.push([name + ' — ' + pkg.license, ...texts].join('\n\n'))
}
assert.ok(notices.length > 0)
const licenses = join(meta.target_directory, 'DEPENDENCY-LICENSES.txt')
writeFileSync(licenses, notices.sort().join('\n\n') + '\n')
const file = join(meta.target_directory, 'reldoc-' + version + '-' + host + '.zip')
run('git', ['archive', '--format=zip', '--prefix=reldoc-' + version + '/', '--add-file=' + executable,
  '--add-file=' + licenses, '--output=' + file, 'HEAD'])
console.log(file)
console.log('SHA-256', createHash('sha256').update(readFileSync(file)).digest('hex'))
