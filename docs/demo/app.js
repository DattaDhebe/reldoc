import { review, defaultLimit, requiredLimit, measures, builds, cli, budgetPolicy, exportDemo } from './model.js'

const $ = id => document.getElementById(id)
const icon = name => `<svg aria-hidden="true"><use href="#${name}"/></svg>`
const tr = (en, es) => spanish ? es : en
const fmt = n => n.toLocaleString(tr('en-US', 'es-ES'), { useGrouping: 'always' })
const bytes = n => fmt(n) + ' B'
const langNames = { ar: ['Arabic', 'Árabe'], en: ['English', 'Inglés'], fr: ['French', 'Francés'], es: ['Spanish', 'Español'], ja: ['Japanese', 'Japonés'] }
const language = p => p.locales.map(code => tr(...langNames[code])).join(' + ')
const strings = [...document.querySelectorAll('[data-es]')].map(el => [el, el.innerHTML])
const setup = new URLSearchParams(location.search)
let spanish = setup.get('lang') === 'es'
let mode = 'compare'
let selected = measures.profile
let limit = defaultLimit

function translate () {
  for (const [el, english] of strings) el.innerHTML = tr(english, el.dataset.es)
  document.documentElement.lang = tr('en', 'es')
  document.title = tr('RelDoc · Interactive Android release demo', 'RelDoc · Demo interactiva de versiones Android')
  $('headline').innerHTML = tr('Would you <em>ship</em> this build?', '¿<em>Publicarías</em> esta versión?')
  $('language').querySelector('span').textContent = tr('ES', 'EN')
  $('language').lang = tr('es', 'en')
  $('language').setAttribute('aria-label', tr('Español', 'English'))
  $('reset').setAttribute('aria-label', tr('Reset demo', 'Reiniciar demo'))
  $('range').setAttribute('aria-label', tr('Growth limit in bytes', 'Límite de aumento en bytes'))
  $('max').textContent = bytes(100000)
  document.querySelector('.challenge-link').href = tr('challenge/', 'challenge/?lang=es')
  document.querySelector('.docs').href = 'https://github.com/DattaDhebe/reldoc/blob/main/docs/' + tr('android', 'es') + '.md'
}

function position (pass) {
  return `<span class="node ${pass ? 'ok' : 'bad'}">${icon(pass ? 'check' : 'cross')}</span>`
}

function graph (row) {
  if (mode === 'size') {
    // The same scale for every profile. The mark is the visitor's limit.
    const pct = n => (100 * n / Number($('range').max)) + '%'
    return `<span class="growth" aria-hidden="true"><span class="track">
      <span class="bar ${row.pass ? 'ok' : 'bad'}" style="width:${pct(row.delta)}"></span>
      <span class="marker" style="left:${pct(limit)}"></span>
      </span><b>${row.delta ? '+' : ''}${bytes(row.delta)}</b>${position(row.pass)}</span>`
  }
  const checkpoints = [true, !row.missing]
  if (mode === 'verify') checkpoints.push(true)
  const points = checkpoints.map((pass, i) =>
    `<span class="point">${i ? '<span class="link"></span>' : ''}${position(pass)}</span>`)
  return `<span class="path" aria-hidden="true">${points.join('')}</span>`
}

function drawRows (rows) {
  const count = rows.filter(r => r.pass).length
  $('score').innerHTML = `<span class="meter" aria-hidden="true">${rows.map(r => `<i class="${r.pass ? 'ok' : 'bad'}"></i>`).join('')}</span>${count}/4 ${tr('passed', 'aprobados')}`
  const files = builds[mode]
  $('columns').innerHTML = `<span>${tr('Device', 'Dispositivo')}</span>` + (mode === 'size'
    ? `<span class="axis">${tr('Download growth', 'Aumento de descarga')}<small>${tr('│ Limit','│ Límite')}</small></span>`
    : `<span class="path">${files.map(file => `<span>${file}</span>`).join('')}</span>`)

  // Keep the buttons in the DOM when the selection or budget changes.
  for (const row of rows) {
    let button = $(row.id)
    if (!button) {
      button = document.createElement('button')
      button.id = row.id
      button.className = 'device'
      button.addEventListener('click', () => {
        selected = row.id
        render()
      })
      $('rows').append(button)
    }
    const match = row.id === selected
    const result = mode === 'size' ? `+${bytes(row.delta)}`
      : row.state === 'missing' ? tr('Missing library', 'Falta la biblioteca')
        : row.state === 'restored' ? tr('Library restored', 'Biblioteca restaurada') : tr('Library present', 'Biblioteca presente')
    button.setAttribute('aria-pressed', String(match))
    button.setAttribute('aria-label', [row.cpu, language(row), result, row.pass ? tr('Pass', 'Aprobado') : tr('Fail', 'Falló')].join(', '))
    button.classList.toggle('failed', !row.pass)
    button.innerHTML = `<span class="profile"><span class="phone" aria-hidden="true"></span>
      <span><b>${row.cpu}</b><small>${language(row)}</small></span></span>
      ${graph(row)}${icon('chevron')}`
  }
}

function showDetail (row, exitCode) {
  const failed = exitCode === 1
  const budget = mode === 'size'
  const selectedLabel = `${row.cpu} · ${language(row)}`
  $('badge').className = failed ? 'bad' : 'ok'
  $('badge').innerHTML = icon(failed ? 'cross' : 'check') +
    (failed ? tr('Check failed', 'Falló la prueba') : tr('Check passed', 'Prueba superada'))
  $('exit').textContent = 'exit ' + exitCode
  let headline, explanation, evidence, action
  if (budget) {
    headline = failed ? tr('Over budget', 'Límite superado') : tr('Within budget', 'Dentro del límite')
    const extra = requiredLimit - limit
    explanation = failed
      ? tr(`Both ARM64 downloads exceed the limit by ${bytes(extra)} each.`, `Las dos descargas ARM64 superan el límite en ${bytes(extra)} cada una.`)
      : tr(`The largest increase is ${bytes(requiredLimit)}. An exact match passes.`, `El mayor aumento es de ${bytes(requiredLimit)}. Igualar el límite es válido.`)
    evidence = `<div class="metrics"><b>${selectedLabel}</b><span>${bytes(row.before)} → ${bytes(row.after)}</span></div>`
    action = failed ? tr('Set exact passing limit', 'Usar el límite mínimo') : tr('Try one byte below', 'Probar un byte menos')
  } else {
    const missing = row.state === 'missing'
    const restored = row.state === 'restored'
    if (missing) {
      headline = tr('Missing library', 'Falta una biblioteca')
      explanation = tr('The app bundle contains libvoice.so, but the APKs delivered to this ARMv7 profile leave it out.', 'El paquete contiene libvoice.so, pero los APK de este perfil ARMv7 omiten el archivo.')
    } else if (restored) {
      headline = tr('Library restored', 'Biblioteca restaurada')
      explanation = tr('The rebuilt APKs include libvoice.so again. On a real device, test that the app loads it and plays audio.', 'Los APK corregidos vuelven a incluir libvoice.so. En un dispositivo real, comprueba que la app carga la biblioteca y reproduce audio.')
    } else {
      headline = tr('Library present', 'Biblioteca presente')
      explanation = failed
        ? tr('This profile still receives libvoice.so. Select ARMv7 to see why the release check failed.', 'Este perfil recibe libvoice.so. Selecciona ARMv7 para ver por qué falló la prueba.')
        : tr('This profile received libvoice.so in all three builds. The ARMv7 package now includes it too.', 'Este perfil recibió libvoice.so en las tres versiones. El paquete ARMv7 también la incluye ahora.')
    }
    evidence = `<div class="evidence">
      <div>${icon('chip')} <strong>${selectedLabel}</strong><small>API ${row.sdk} · ${row.dpi} dpi</small></div>
      <code>lib/${row.abi}/libvoice.so</code>
    </div>`
    action = mode === 'compare' ? tr('Verify fixed build', 'Verificar la corrección') : tr('Try a size budget', 'Probar un límite')
  }
  $('detail').innerHTML = `<h2 id="finding">${headline}</h2><p>${explanation}</p>${evidence}`
  $('budget').hidden = !budget
  $('action').querySelector('span').textContent = action
}

function render () {
  const { rows, exitCode } = review(mode, limit)
  $('workspace').dataset.mode = mode
  for (const button of document.querySelectorAll('[data-mode].scenario')) {
    button.setAttribute('aria-pressed', String(button.dataset.mode === mode))
  }
  drawRows(rows)
  showDetail(rows.find(row => row.id === selected), exitCode)
  $('command').textContent = cli(mode)
  $('policyBlock').hidden = mode !== 'size'
  $('policy').textContent = JSON.stringify(budgetPolicy(limit))
  $('copyNotice').textContent = ''
  $('hint').textContent = mode === 'size'
    ? tr('Estimated change from good.aab to growth.aab.', 'Cambio estimado entre good.aab y growth.aab.')
    : tr('Select a profile to inspect its results.', 'Selecciona un perfil para ver los detalles.')
}

function setLimit (value) {
  limit = value
  $('exact').value = $('range').value = String(limit)
  $('invalid').hidden = true
  $('exact').removeAttribute('aria-invalid')
  render()
}

function switchMode (next) {
  mode = next
  selected = next === 'size' ? 'arm64-ar' : measures.profile
  setLimit(limit)
}

for (const button of $('modes').querySelectorAll('[data-mode]')) {
  button.classList.add('scenario')
  button.addEventListener('click', () => switchMode(button.dataset.mode))
}
$('action').addEventListener('click', () => {
  if (mode === 'size') setLimit(limit < requiredLimit ? requiredLimit : requiredLimit - 1)
  else switchMode(mode === 'compare' ? 'verify' : 'size')
})
$('range').addEventListener('input', event => setLimit(event.target.valueAsNumber))
$('exact').addEventListener('input', event => {
  const input = event.target
  const valid = input.validity.valid && Number.isSafeInteger(input.valueAsNumber)
  $('invalid').hidden = valid
  input.setAttribute('aria-invalid', String(!valid))
  if (valid) {
    limit = input.valueAsNumber
    $('range').value = String(limit)
    render()
  }
})
$('exact').addEventListener('blur', () => setLimit(limit))
$('language').addEventListener('click', () => {
  spanish = !spanish
  translate()
  render()
  const url = new URL(location.href)
  if (spanish) url.searchParams.set('lang', 'es')
  else url.searchParams.delete('lang')
  history.replaceState(null, '', url)
})
function toggleInstructions (open) {
  $('instructions').hidden = !open
  $('show').setAttribute('aria-expanded', String(open))
  if (open) $('instructions').scrollIntoView({ block: 'nearest' })
}
$('show').addEventListener('click', () => toggleInstructions($('instructions').hidden))
$('reset').addEventListener('click', () => {
  limit = defaultLimit
  toggleInstructions(false)
  switchMode('compare')
})
for (const button of document.querySelectorAll('[data-copy]')) {
  button.addEventListener('click', async () => {
    const content = $(button.dataset.copy)
    try {
      await navigator.clipboard.writeText(content.textContent)
      $('copyNotice').textContent = tr('Copied.', 'Copiado.')
    } catch {
      const selection = window.getSelection()
      selection.selectAllChildren(content)
      $('copyNotice').textContent = tr('Copy the selected text manually.', 'Copia el texto seleccionado.')
    }
  })
}
$('export').addEventListener('click', () => {
  const blob = new Blob([JSON.stringify(exportDemo(mode, limit), null, 2) + '\n'], { type: 'application/json' })
  const link = document.createElement('a')
  link.href = URL.createObjectURL(blob)
  link.download = 'reldoc-' + mode + '-demo.json'
  document.body.append(link)
  link.click()
  link.remove()
  setTimeout(() => URL.revokeObjectURL(link.href), 30000)
})
translate()
switchMode('compare')
$('fallback').hidden = true
$('workspace').hidden = false
