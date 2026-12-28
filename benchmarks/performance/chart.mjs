// Only measured AAB delivery times appear here. Each bar starts at zero.
export function chart (result) {
  const rows = result.rows.filter(r => r.mode === 'delivery')
  const max = Math.max(...rows.flatMap(({ base, current }) => [base.warm, current.warm]))
  const secs = n => (n / 1000).toFixed(2) + ' s'
  const primary = rows.find(row => row.profiles === 16)
  const change = primary.reduction
  const label = (100 * Math.abs(change)).toFixed(1) + '% ' + (change >= 0 ? 'less' : 'more') + ' time'
  const bars = rows.map(({ profiles, base, current }, i) => {
    const top = 145 + i * 90
    const bar = (time, y, color) => {
      const width = +(time * 606 / max).toFixed(2)
      return `<rect x="162" y="${y}" width="${width}" height="19" fill="${color}"/>
    <text x="${172 + Math.round(width)}" y="${y + 16}">${secs(time)}</text>`
    }
    return `<g>
    <text x="35" y="${top + 28}" font-weight="bold">${profiles} ${profiles === 1 ? 'profile' : 'profiles'}</text>
    ${bar(base.warm, top, '#475569')}
    ${bar(current.warm, top + 26, '#007266')}
  </g>`
  }).join('\n  ')
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 930 565" role="img" aria-labelledby="title desc">
  <title id="title">Time to compare two Android bundles by device count</title>
  <desc id="desc">${rows.map(r => r.profiles + (r.profiles === 1 ? ' device, ' : ' devices, ') + secs(r.base.warm) + ' in 0.4 and ' + secs(r.current.warm) + ' in 0.5.').join(' ')}</desc>
  <rect width="930" height="565" rx="16" fill="#f8fafc"/>
  <g font-family="system-ui, sans-serif" font-size="18" fill="#17263d">
  <text x="35" y="48" font-size="28" font-weight="bold">Android delivery · ${label} at 16 profiles</text>
  <text x="35" y="82">Warm time on Windows x64 for the same two AABs. Shorter is faster.</text>
  <rect x="35" y="102" width="18" height="16" fill="#475569"/>
  <text x="63" y="116">RelDoc 0.4.0</text>
  <rect x="238" y="102" width="18" height="16" fill="#007266"/>
  <text x="266" y="116">RelDoc 0.5.0</text>
  ${bars}
  <text x="35" y="525" font-size="16">16 profiles use three warm runs (median). Other counts use one warm run each.</text>
  <text x="35" y="548" font-size="16">Source-built example app · same host · measured reports match · timings vary with load</text>
  </g>
</svg>
`
}
