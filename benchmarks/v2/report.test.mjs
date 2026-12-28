import assert from 'node:assert/strict'
import test from 'node:test'
import { chart, report } from './report.mjs'
import { score } from './score.mjs'

const gap = { id: 'NATIVE_MISSING', profile: 'arm', module: 'base', path: 'lib/arm64-v8a/libapp.so' }
const blockers = [{ ...gap, stage: 'candidate' }]
const plan = (id, details = {}) => ({
  id, project: 'first', pair: 'a-b', profile: 'arm', origin: 'upstream', split: 'development',
  cleanBaseline: true, exit: 0, blockers: [], changes: [], ...details
})
const labels = [
  plan('ok'), plan('other', { profile: 'x86' }),
  plan('drop', { origin: 'modified', exit: 1, blockers }),
  plan('fixed', {
    project: 'second', origin: 'modified', split: 'held-out', blockers,
    changes: [{ ...gap, state: 'resolved' }]
  }),
  plan('fault', { project: 'fixture', pair: 'x-y', origin: 'generated', cleanBaseline: false, exit: 2 })
]
const predictions = () => labels.map(({ id, exit, blockers, changes }) =>
  structuredClone({ id, exit, blockers, changes }))

test('both views are deterministic, side-effect free and terminated by one LF', () => {
  const summary = score(labels, predictions())
  const saved = JSON.stringify(summary)
  for (const view of [chart, report]) {
    const rendered = view(summary)
    assert.equal(rendered, view(JSON.parse(saved)))
    assert.match(rendered, /[^\n]\n$/)
    assert.doesNotMatch(rendered, /\r|NaN|Infinity|null/)
  }
  assert.equal(JSON.stringify(summary), saved)
})

test('chart describes every expected class and the undefined rates without relying on color', () => {
  const svg = chart(score(labels, predictions()))
  assert.match(svg, /role="img" aria-labelledby="title desc"/)
  assert.match(svg, /<title id="title">Release decisions across 5 cases<\/title>/)
  assert.match(svg, /<desc id="desc">2 real projects +· +2 release pairs +· +2 profiles/)
  assert(svg.includes('All cases, 5 cases. Expected passes 3, blocks 1 and incomplete outcomes 1.'))
  assert(svg.includes('Upstream, 2 cases. Expected passes 2, blocks 0 and incomplete outcomes 0. Precision undefined, recall undefined.'))
  assert(svg.includes('Development, 4 cases.'))
  assert(svg.includes('Held out, 1 case.'))
  assert(svg.includes('>—</text>'))
  assert(svg.includes('static APK checks'))
  const widths = new Map()
  for (const [, y, width] of svg.matchAll(/<rect x="\d+" y="(\d+)" width="(\d+)" height="21"/g)) {
    widths.set(y, (widths.get(y) ?? 0) + Number(width))
  }
  assert.deepEqual([...widths.values()], Array(7).fill(248))
})

test('Markdown separates origins, splits, real projects, clean baselines, paths and states', () => {
  const md = report(score(labels, predictions()))
  assert(md.includes('The v2 score gates passed.'))
  assert(md.includes('| All cases | 2 | 2 | 2 | 5 | 3 | 1 | 1 |'))
  assert(md.includes('| Clean baseline | 2 | 2 | 2 | 4 | 3 | 1 | 0 |'))
  assert(md.includes('| Project first | 1 | 1 | 2 | 3 | 2 | 1 | 0 |'))
  assert(md.includes('| Generated | 0 | 0 | 1 | 1 | 0 | 0 | 1 |'))
  assert(md.includes('| Generated | 0 / 0 | — | 0 | 0 | 0 | — | — | 0 | — |'))
  assert(md.includes('| Modified | 2 | 0 | 0 | 100% | 100% | 2 / 2 | 0 / 0 | 2 / 2 |'))
  assert(md.includes('| Held out | 1 / 1 / 1 | 1 / 1 / 1 |'))
  assert(md.includes('market coverage'))
  assert.doesNotMatch(md, /Project fixture|Mismatched cases/)
})

test('misses, unsafe passes and wrong verification states remain visible on a failed run', () => {
  const p = predictions().filter(r => r.id !== 'drop')
  p.find(r => r.id === 'fault').exit = 0
  p.find(r => r.id === 'fixed').changes[0].state = 'persistent'
  const s = score(labels, p)
  assert(chart(s).includes('Precision undefined, recall 0%.'))
  const md = report(s)
  assert(md.includes('The v2 score gates failed.'))
  assert(md.includes('**2 of 5 cases**'))
  assert(md.includes('| All cases | 1 | 0 | 0 | 1 | 1 | 3 |'))
  assert(md.includes('| Held out | 0 / 1 / 1 | 0 / 0 / 1 | 0 / 1 / 0 |'))
  assert(md.includes('| drop | 1 | Invalid | 1 | 0 | 0 | 0 |'))
  assert(md.includes('| fault | 2 | 0 | 0 | 0 | 0 | 0 |'))
})

test('empty controls and untrusted identifiers cannot invent a rate or break table cells', () => {
  const empty = score([], [])
  for (const view of [chart, report]) assert.doesNotMatch(view(empty), /NaN|Infinity|\d%/)
  const md = report(score([plan('x|y\n# forged', { project: '<tag> & a*b' })], []))
  assert(md.includes('Project &lt;tag&gt; &amp; a\\*b'))
  assert(md.includes('| x\\|y # forged |'))
  assert.doesNotMatch(md, /<tag>|\n# forged/)
})
