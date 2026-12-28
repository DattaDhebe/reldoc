// Both publications are pure views of the same scored evidence.
const number = new Intl.NumberFormat('en-US').format
const quantity = (count, unit) => number(count) + ' ' + unit + (count === 1 ? '' : 's')
const percent = new Intl.NumberFormat('en-US', { style: 'percent', maximumFractionDigits: 2 }).format
function rate (value) {
  if (value === null) return '—'
  const display = percent(value)
  if (display === '100%' && value < 1) return '>99.99%'
  if (display === '0%' && value > 0) return '<0.01%'
  return display
}

function groups ({ all, cleanBaseline, origins, splits }) {
  return [
    ['All cases', all], ['Clean baseline', cleanBaseline],
    ['Upstream', origins.upstream], ['Modified', origins.modified], ['Generated', origins.generated],
    ['Development', splits.development], ['Held out', splits['held-out']]
  ].filter(([, result]) => result)
}

function classes ({ decision, incomplete }) {
  const blocks = decision.tp + decision.fn
  return [decision.decidable - blocks, blocks, incomplete.expected]
}

const ink = '#38132f'
const muted = '#704260'
const colors = ['#117267', '#cd1e62', '#724878']
const xml = value => String(value).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')

export function chart (summary) {
  const { all } = summary
  const title = `Release decisions across ${quantity(all.cases, 'case')}`
  const scope = [quantity(all.projects, 'real project'), quantity(all.pairs, 'release pair'),
    quantity(all.profiles, 'profile')].join('   ·   ')
  const desc = [scope + '.']
  const content = []
  const text = (x, y, size, value, fill = ink, anchor = 'start', weight = 700) =>
    content.push(`  <text x="${x}" y="${y}" font-size="${size}" font-weight="${weight}" text-anchor="${anchor}" fill="${fill}">${xml(value)}</text>`)
  const rect = (x, y, width, height, fill) =>
    content.push(`  <rect x="${x}" y="${y}" width="${width}" height="${height}" fill="${fill}"/>`)

  text(44, 63, 40, title)
  text(1236, 60, 24, 'RELDOC   /   V2', muted, 'end')
  text(44, 108, 26, scope, muted, 'start', 400)
  text(44, 167, 22, 'Group', muted)
  text(296, 167, 22, 'Cases', muted, 'end')
  text(336, 167, 22, 'Expected mix', muted)
  const columns = [688, 805, 988]
  for (const [i, label] of ['Pass', 'Block', 'Incomplete'].entries()) {
    rect([612, 719, 847][i], 151, 16, 16, colors[i])
    text(columns[i], 167, 22, label, muted, 'end')
  }
  text(1126, 167, 22, 'Precision', muted, 'end')
  text(1236, 167, 22, 'Recall', muted, 'end')

  let y = 183
  for (const [name, group] of groups(summary)) {
    if (['All cases', 'Upstream', 'Development'].includes(name)) {
      rect(44, y, 1192, 2, '#e6ccda')
      y += 14
    }
    const { cases, decision } = group
    const counts = classes(group)
    text(44, y + 27, 24, name)
    text(296, y + 27, 24, number(cases), ink, 'end')
    // Each bar is normalized within one group. Round cumulative positions
    // so the right edge stays aligned, even for uneven thirds.
    let count = 0
    let left = 0
    for (const [i, value] of counts.entries()) {
      count += value
      const right = cases ? Math.round(248 * count / cases) : 0
      if (right > left) rect(336 + left, y + 7, right - left, 21, colors[i])
      left = right
      text(columns[i], y + 27, 24, number(value), ink, 'end')
    }
    text(1126, y + 27, 24, rate(decision.precision), ink, 'end')
    text(1236, y + 27, 24, rate(decision.recall), ink, 'end')
    const spoken = value => value === null ? 'undefined' : rate(value)
    desc.push(`${name}, ${quantity(cases, 'case')}. Expected passes ${number(counts[0])}, blocks ${number(counts[1])} and incomplete outcomes ${number(counts[2])}. Precision ${spoken(decision.precision)}, recall ${spoken(decision.recall)}.`)
    y += 50
  }
  rect(44, y, 1192, 2, '#e6ccda')
  const notes = [
    'Bars show expected outcomes within each group. Precision and recall measure blocking decisions.',
    'An em dash means the rate is undefined. Groups overlap and reuse releases, profiles and policies.',
    'These static APK checks do not measure runtime behavior, store delivery or market coverage.'
  ]
  for (const [i, note] of notes.entries()) text(44, y + 43 + 34 * i, 22, note, muted, 'start', 400)
  const height = y + 140
  return `<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="${height}" viewBox="0 0 1280 ${height}" role="img" aria-labelledby="title desc">
  <title id="title">${xml(title)}</title>
  <desc id="desc">${xml([...desc, ...notes].join(' '))}</desc>
  <style>text{font-family:Arial,"Liberation Sans",sans-serif;font-variant-numeric:tabular-nums}</style>
  <rect x="1" y="1" width="1278" height="${height - 2}" rx="16" fill="#fff6f9" stroke="#ebd3df" stroke-width="2"/>
${content.join('\n')}
</svg>
`
}

// Project and case identifiers can contain Markdown or HTML punctuation.
const identifier = value => xml(value.replace(/[\r\n]+/g, ' ')).replace(/[\\|`*_[\]]/g, '\\$&')
const ratio = (matched, expected) => number(matched) + ' / ' + number(expected)
const stateCounts = result => [result.matched, result.actual, result.expected].map(number).join(' / ')
const classification = ({ tp, fp, fn, precision, recall }) =>
  [tp, fp, fn].map(number).concat(rate(precision), rate(recall))

function table (columns, data, cells) {
  const line = values => '| ' + values.join(' | ') + ' |'
  return [
    line(columns), line(columns.map((_, i) => i ? '---:' : '---')),
    ...data.map(([name, result]) => line([name, ...cells(result)]))
  ].join('\n')
}

export function report (summary) {
  const { all, projects, gates, mismatches } = summary
  // Generated cases are already represented by their origin, with zero real projects.
  const data = [...groups(summary), ...Object.keys(projects).sort().filter(name => projects[name].projects)
    .map(name => ['Project ' + identifier(name), projects[name]])]
  const failed = Object.keys(gates).filter(key => !gates[key]).sort()
  const sections = [
    '# RelDoc benchmark v2',
    summary.passed ? '**The v2 score gates passed.**' : `**The v2 score gates failed.** Failed checks include ${failed.map(identifier).join(', ')}.`,
    `The analyzer matched the exit, blocking findings and verification states in **${number(all.exact)} of ${quantity(all.cases, 'case')}**. Each comparison or three-build verification contributes one case.`,
    '## Case mix',
    'The table groups cases by baseline, origin, split and project. Groups overlap. Modified copies share their upstream release pair. Generated fixtures count toward cases and profiles only. The clean subset uses the frozen baseline labels.',
    table(['Group', 'Projects', 'Release pairs', 'Profiles', 'Cases', 'Expected pass', 'Expected block', 'Expected incomplete'],
      data, g => [g.projects, g.pairs, g.profiles, g.cases, ...classes(g)].map(number)),
    '## Release decisions',
    'Exit 1 is positive and exit 0 is negative. Precision divides true positives by predicted blocks. Recall divides true positives by expected blocks. An em dash means the denominator is zero.',
    'Coverage divides completed decisions by decidable cases. Accuracy uses the same denominator. An unexpected exit 2 or invalid prediction reduces coverage and accuracy and counts as a miss on an expected block.',
    table(['Group', 'Decided / decidable', 'Coverage', 'TP', 'FP', 'FN', 'Precision', 'Recall', 'TN', 'Accuracy'],
      data, ({ decision: d }) => [ratio(d.classified, d.decidable), rate(d.coverage), ...classification(d), number(d.tn), rate(d.accuracy)]),
    '## Blocking findings and mandatory paths',
    'Both stages count, including known blockers on incomplete runs. A match requires the same stage, rule, profile, module and exact path including ABI. Path columns show detected / expected. A mandatory case needs every required path and the correct exit.',
    table(['Group', 'TP', 'FP', 'FN', 'Precision', 'Recall', 'Candidate paths', 'Fix paths', 'Mandatory cases'],
      data, ({ findings, mandatory: m }) => [
        ...classification(findings), ratio(m.candidate.detected, m.candidate.expected),
        ratio(m.fix.detected, m.fix.expected), ratio(m.detectedCases, m.cases)
      ]),
    '## Incomplete outcomes and evidence',
    'Expected incomplete cases stay outside the binary decision scores. Recognized cases have a valid exit 2. An unsafe pass is a reported exit 0 on an expected incomplete case, even if the report was invalid. Missing predictions count as invalid.',
    table(['Group', 'Expected', 'Reported', 'Recognized', 'Unsafe passes', 'Invalid predictions', 'Cases with mismatches'],
      data, ({ incomplete: i, invalidEvidence, mismatches }) =>
        [i.expected, i.actual, i.recognized, i.passed, invalidEvidence, mismatches.length].map(number)),
    '## Verification changes',
    'Each cell shows matched / reported / expected changes. A match requires the correct state on the same finding. Swapping two states can leave totals unchanged while losing both matches.',
    table(['Group', 'All changes', 'Resolved', 'Persistent', 'Newly introduced', 'Unverified'],
      data, ({ verification: v }) => [v, v.states.resolved, v.states.persistent,
        v.states.newly_introduced, v.states.unverified].map(stateCounts))
  ]
  if (mismatches.length) {
    sections.push('## Mismatched cases',
      table(['Case', 'Expected exit', 'Actual exit', 'Missed blockers', 'Extra blockers', 'Missed changes', 'Extra changes'],
        mismatches.map(m => [identifier(m.id), m]), m => [
          m.expected, m.actual ?? 'Invalid', m.missedBlockers.length, m.extraBlockers.length,
          m.missedChanges.length, m.extraChanges.length
        ]))
  }
  sections.push('## Limits',
    'The results apply to the selected APKs, policies and profiles. Several cases reuse the same builds. Modified copies and generated fixtures test controlled changes and cannot estimate how often regressions occur upstream. Static checks cannot establish runtime behavior, actual store delivery or market coverage.')
  return sections.join('\n\n') + '\n'
}
