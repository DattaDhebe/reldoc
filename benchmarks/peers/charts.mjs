// One source for the README charts and the checked-in benchmark records.
import assert from 'node:assert/strict'
import { readFileSync, writeFileSync } from 'node:fs'
import { validate, validateArchives } from './validate.mjs'

const json = file => JSON.parse(readFileSync(file, 'utf8'))
const n = value => value.toLocaleString('en-US', { maximumFractionDigits: 1 })
const ink = '#38132f'
const muted = '#704260'
const pink = '#cd1e62'
const teal = '#117267'
const rect = (x, y, w, h, color) =>
  `  <rect x="${x}" y="${y}" width="${w}" height="${h}" fill="${color}"/>`
const text = (x, y, size, value, color = ink, weight = 700, anchor = 'start') =>
  `  <text x="${x}" y="${y}" font-size="${size}" font-weight="${weight}" text-anchor="${anchor}" fill="${color}">${value}</text>`
const frame = (h, title, desc, content) => `<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="${h}" viewBox="0 0 1280 ${h}" role="img" aria-labelledby="title desc">
  <title id="title">${title}</title>
  <desc id="desc">${desc}</desc>
  <style>text{font-family:Arial,"Liberation Sans",sans-serif;font-variant-numeric:tabular-nums}</style>
  <rect x="1" y="1" width="1278" height="${h - 2}" rx="16" fill="#fff6f9" stroke="#ebd3df" stroke-width="2"/>
${content.join('\n')}
</svg>
`

function decisions ({ all, origin }) {
  const { cases, mandatory, incomplete, decision, matrix } = all
  const counts = matrix.map(row => row.reduce((a, b) => a + b, 0))
  const pct = rate => n(rate * 100) + '%'
  const title = `Release decisions across ${n(cases)} cases`
  const desc = `${n(counts[1])} blocked, ${n(counts[0])} passed, ${n(counts[2])} incomplete or invalid. ${n(all.correctExits)} correct outcomes.`
  const content = [
    text(44, 63, 40, title),
    text(1236, 60, 24, 'RELDOC   /   V1', muted, 700, 'end'),
    text(44, 109, 26, `${n(origin.synthetic.cases)} synthetic cases   ·   ${origin.real.cases} real-build cases   ·   ${origin['mutated-real'].cases} modified APK cases`, muted, 400)
  ]
  let x = 44
  for (const [i, [value, label, color]] of [
    [counts[1], 'Blocked', pink], [counts[0], 'Passed', teal], [counts[2], 'Incomplete or invalid', '#724878']
  ].entries()) {
    const width = Math.round(1192 * value / cases)
    const labelX = [44, 428, 796][i]
    content.push(rect(x, 146, width, 44, color),
      rect(labelX, 218, 23, 23, color), text(labelX + 36, 239, 29, `${n(value)}  ${label}`))
    x += width
  }
  content.push(rect(44, 275, 1192, 2, '#e6ccda'))
  const stats = [
    [pct(decision.precision), 'Precision'],
    [pct(decision.recall), 'Recall'],
    [n(mandatory.detectedCases) + ' / ' + n(mandatory.cases), 'Mandatory cases detected'],
    [String(incomplete.passed), 'False passes on incomplete inputs']
  ]
  for (const [i, [metric, label]] of stats.entries()) {
    const left = [44, 277, 496, 860][i]
    content.push(text(left, 346, 50, metric), text(left, 387, 23, label, muted))
  }
  content.push(text(44, 450, 24, `Precision and recall use the ${n(decision.decidable)} decidable cases. The results apply to this test set.`, muted, 400))
  return frame(488, title, desc, content)
}

function elapsed (runs) {
  for (const run of runs) {
    validate(run)
    validateArchives(run, json('benchmarks/peers/v1/archives.json'))
  }
  const [{ latencyMs: a, ...first }, { latencyMs: b, ...second }] = runs
  assert.deepEqual(first, second, 'Host, tool versions or observations differ between runs')
  const rows = ['aab', 'apk'].flatMap(type => ['reldoc', 'diffuse'].map(tool => {
    const times = [...a[type][tool], ...b[type][tool]].sort((x, y) => x - y)
    const median = (times[11] + times[12]) / 2
    return { type, tool, median, min: times[0], max: times[23] }
  }))
  console.table(rows)
  const title = 'Archive comparison time'
  const desc = rows.map(r => `${r.type.toUpperCase()} ${r.tool} ${n(r.median)} ms`).join('. ') + '.'
  const content = [
    text(44, 64, 40, title),
    text(1236, 60, 24, 'MEDIAN   /   24 RUNS', muted, 700, 'end'),
    text(44, 112, 26, 'Elapsed time in milliseconds including startup. Shorter bars mean less time.', muted, 400)
  ]
  const max = Math.ceil(Math.max(...rows.map(r => r.median)) / 1000) * 1000
  const left = 367
  const width = 684
  for (let i = 0; i <= 4; i++) {
    const x = left + i * width / 4
    content.push(text(x, 173, 23, n(i * max / 4), muted, 400, 'middle'),
      rect(x, 190, 2, 252, '#e6ccda'))
  }
  content.push(text(44, 257, 27, 'AAB'), text(44, 392, 27, 'APK'), rect(44, 314, 1192, 2, '#e6ccda'))
  for (const [i, r] of rows.entries()) {
    const y = [199, 257, 334, 392][i]
    const rel = r.tool === 'reldoc'
    content.push(text(172, y + 25, 27, rel ? 'RelDoc' : 'Diffuse'),
      rect(left, y, Math.round(width * r.median / max), 32, rel ? pink : ink),
      text(1236, y + 25, 27, n(r.median) + ' ms', ink, 700, 'end'))
  }
  content.push(text(44, 492, 24, 'Windows x64   ·   Android sample bundle and modified LocalSend APK   ·   No device selection', muted),
    text(44, 534, 24, 'Both commands identify the removed library. Diffuse also computes a broader archive diff.', muted, 400))
  return frame(573, title, desc, content)
}

const args = process.argv.slice(2)
assert(!args.length || (args.length === 1 && args[0] === '--write'))
const charts = {
  'assets/benchmark.svg': decisions(json('benchmarks/v1/summary.json')),
  'assets/tool-comparison.svg': elapsed([1, 2].map(i => json('benchmarks/peers/v1/run-' + i + '.json')))
}
for (const [file, svg] of Object.entries(charts)) {
  if (args.length) writeFileSync(file, svg)
  else assert.equal(readFileSync(file, 'utf8'), svg, 'Chart drift in ' + file)
}
