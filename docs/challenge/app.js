import { review, defaultLimit, measures, requiredLimit } from '../demo/model.js'
import { check } from './check.js'
import { completion, drawCard } from './card.js'

const $ = id => document.getElementById(id)
const steps = ['inspect', 'verify', 'budget']
const strings = [...document.querySelectorAll('[data-es]')].map(el => [el, el.textContent])
const original = review('compare').rows
const restored = review('verify').rows.find(row => row.id === measures.profile)
const url = new URL(location.href)
let spanish = url.searchParams.get('lang') === 'es'
let index, picked, decision, budget, result
const tr = (en, es) => spanish ? es : en
const fmt = value => value.toLocaleString(tr('en-US', 'es-ES'), { useGrouping: 'always' })
const stepsText = () => [tr('Inspect', 'Inspección'), tr('Verify', 'Verificación'), tr('Budget', 'Límite')]
const names = { ar: ['Arabic','Árabe'], en: ['English','Inglés'], fr: ['French','Francés'], es: ['Spanish','Español'], ja: ['Japanese','Japonés'] }
const language = row => row.locales.map(code => tr(...names[code])).join(' + ')
const heading = title => '<h2 id="exhibitTitle">' + title + '</h2>'
const tag = (pass, text) => `<b class="${pass ? 'ok' : 'bad'}">${text}</b>`
const status = found => tag(found, found ? tr('Present','Presente') : tr('Missing','Ausente'))
const path = row => 'lib/' + row.abi + '/libvoice.so'

function translate () {
  document.documentElement.lang = tr('en', 'es')
  document.title = tr('RelDoc · Android release challenge', 'RelDoc · Reto de lanzamiento de Android')
  $('language').lang = tr('es', 'en')
  $('language').textContent = tr('ES', 'EN')
  $('language').setAttribute('aria-label', tr('Español', 'English'))
  for (const [el, en] of strings) el.textContent = tr(en, el.dataset.es)
  $('demo').href = document.querySelector('.brand').href = tr('../', '../?lang=es')
  $('prompt').textContent = tr(
    'In a local RelDoc checkout, read docs/evidence/windows-2026-12-27.txt. Identify the profile, library path and selected APKs for the missing library. Cite the verification result and say what still needs a device test. For the separate growth.aab comparison, calculate the smallest passing per-device growth limit in bytes. Show what happens one byte below it. Use only the recorded evidence.',
    'En una copia local de RelDoc, lee docs/evidence/windows-2026-12-27.txt. Identifica el perfil, la ruta de la biblioteca ausente y los APK seleccionados. Cita el resultado de la verificación y di qué falta probar en un dispositivo. Para la comparación independiente con growth.aab, calcula el límite mínimo de aumento en bytes por perfil. Explica qué pasa con un byte menos. Usa solo los resultados registrados.'
  )
  $('notice').textContent = ''
}

function inspect () {
  $('question').textContent = tr('Which device lost the library?', '¿A qué dispositivo le falta la biblioteca?')
  $('ask').textContent = tr('Inspect each profile. Flag the one that no longer receives libvoice.so in its APKs.', 'Revisa los perfiles y marca el que ya no recibe libvoice.so en sus APK.')
  $('exhibit').innerHTML = heading(tr('Choose a device', 'Elige un dispositivo')) +
    '<p>' + tr('The bundle contains the audio library. Each device gets a different selection of files.', 'El paquete contiene la biblioteca de audio. Cada dispositivo recibe una selección de archivos.') + '</p>' +
    '<div class="devices-grid">' + original.map(row =>
      `<button type="button" class="choice" data-device="${row.id}"><span class="phone" aria-hidden="true"></span>
       <span>${row.cpu}<small>${language(row)}</small></span></button>`).join('') + '</div>' +
    '<p id="spec"></p>'
  $('controls').innerHTML = '<div id="files" role="status" aria-atomic="true"></div>'
  for (const button of $('exhibit').querySelectorAll('button')) {
    button.addEventListener('click', () => {
      picked = button.dataset.device
      result = ''
      showProfile()
      feedback()
    })
  }
  showProfile()
}

function showProfile () {
  const row = original.find(row => row.id === picked)
  for (const button of $('exhibit').querySelectorAll('button')) {
    button.setAttribute('aria-pressed', String(button.dataset.device === picked))
  }
  $('spec').textContent = `${row.id}  ·  API ${row.sdk}  ·  ${row.dpi} dpi`
  $('files').innerHTML = `<code>${path(row)}</code>
    <div class="readout">good.aab ${status(true)}</div>
    <div class="readout">broken.aab ${status(row.pass)}</div>`
}

function verify () {
  $('question').textContent = tr('What does the fix prove?', '¿Qué demuestra la corrección?')
  $('ask').textContent = tr('The rebuilt package passed verification. Choose the claim supported by these results.', 'La nueva compilación pasó la verificación. Elige la conclusión que respaldan los datos.')
  $('exhibit').innerHTML = heading(tr('ARMv7 · Spanish', 'ARMv7 · Español')) +
    `<div class="trace"><code>${path(restored)}</code><code>${measures.splits.join(' + ')}</code></div>
    <div class="stage">good.aab ${status(true)}</div>
    <div class="stage">broken.aab ${status(false)}</div>
    <div class="stage">fixed.aab ${status(restored.pass)}</div>
    <div class="stage"><code>reldoc verify</code> ${tag(restored.pass, 'exit ' + review('verify').exitCode)}</div>`
  const options = [
    ['playback', tr('Audio playback works on every phone.', 'El audio funciona en todos los teléfonos.')],
    ['delivery', tr('The library is back. Playback still needs a device test.', 'La biblioteca volvió. Falta probar el audio en un dispositivo.')],
    ['blocked', tr('The rebuild is still missing the file.', 'A la nueva compilación aún le falta el archivo.')]
  ]
  $('controls').innerHTML = '<div role="radiogroup" aria-labelledby="question">' + options.map(([id, label]) =>
    `<label class="answer"><input type="radio" name="proof" value="${id}" ${decision === id ? 'checked' : ''}>${label}</label>`).join('') + '</div>'
  for (const input of $('controls').querySelectorAll('input')) input.addEventListener('change', () => {
    decision = input.value
    result = ''
    feedback()
  })
}

function showGauges () {
  const valid = check('budget', budget) !== 'invalid'
  const limit = valid ? Number(budget) : defaultLimit
  const { rows } = review('size', limit)
  $('gauges').innerHTML = rows.map(row =>
    `<div class="gauge"><div class="result"><b>${row.cpu} · ${language(row)}</b><span>+${fmt(row.delta)} B</span></div>
      <span class="track" aria-hidden="true"><span class="bar ${!valid || row.pass ? 'ok' : 'bad'}" style="width:${row.delta / 1000}%"></span>
      ${valid ? '<span class="marker" style="left:' + limit / 1000 + '%"></span>' : ''}</span></div>`).join('')
  $('budgetNote').textContent = valid
    ? tr(`${rows.filter(r => r.pass).length}/4 profiles within budget`, `${rows.filter(r => r.pass).length}/4 perfiles dentro del límite`)
    : tr('Enter a whole number from 0 to 100000.', 'Introduce un número entero entre 0 y 100000.')
  $('bytes').setAttribute('aria-invalid', String(!valid))
}

function size () {
  $('question').textContent = tr('What’s the tightest budget?', '¿Cuál es el límite mínimo?')
  $('ask').textContent = tr('Set the smallest limit that passes all four profiles. Each device has its own allowance. A tie passes.', 'Fija el menor límite que admita los cuatro perfiles. Se aplica por dispositivo y la igualdad es válida.')
  $('exhibit').innerHTML = heading(tr('Download growth', 'Aumento de descarga')) +
    '<p>' + tr('Separate build · good.aab → growth.aab. The vertical mark shows your limit.', 'Prueba independiente · good.aab → growth.aab. La marca vertical indica tu límite.') + '</p><div id="gauges"></div>'
  $('controls').innerHTML = `<label for="bytes">${tr('Growth limit in bytes', 'Límite de aumento en bytes')}</label>
    <input id="bytes" type="text" inputmode="numeric" autocomplete="off" aria-describedby="budgetNote"> B
    <p id="budgetNote" role="status"></p>`
  $('bytes').value = budget
  $('bytes').addEventListener('input', event => {
    budget = event.target.value.trim()
    result = ''
    showGauges()
    feedback()
  })
  showGauges()
}

function complete () {
  const card = completion(spanish)
  $('exhibit').innerHTML = heading(tr('Your release review', 'Tu revisión')) +
    '<canvas id="card" width="1200" height="630" role="img" hidden></canvas>' +
    [tr('ARMv7 lost libvoice.so', 'ARMv7 perdió libvoice.so'), tr('The rebuild restored the file', 'La nueva compilación restauró el archivo'),
      tr('Minimum growth limit', 'Límite mínimo') + ' · ' + fmt(requiredLimit) + ' B'].map(text =>
      `<div class="summary-line"><span>${text}</span><b>✓</b></div>`).join('')
  $('question').textContent = card.result
  $('ask').textContent = tr('You caught the missing library, checked the fix and set the exact budget. Next, test loading and playback on a real device before shipping.', 'Detectaste la biblioteca ausente, verificaste la corrección y fijaste el límite exacto. Prueba la carga y la reproducción en un dispositivo real antes de publicar.')
  $('controls').innerHTML = `<div class="share">
    <button type="button" id="downloadCard" hidden>${tr('Download PNG', 'Descargar PNG')}</button>
    <button type="button" id="copyResult">${tr('Copy result and link', 'Copiar resultado y enlace')}</button>
  </div>
  <p id="shareNotice" role="status"></p>
  <p id="shareText" hidden></p>`
  const notice = $('shareNotice')
  const fallback = $('shareText')
  $('copyResult').addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(card.message)
      fallback.hidden = true
      notice.textContent = tr('Copied. No answers included.', 'Copiado sin las respuestas.')
    } catch {
      notice.textContent = tr('Copy this text to share your result.', 'Copia el texto para compartir tu resultado.')
      fallback.textContent = card.message
      fallback.hidden = false
      if (fallback.isConnected) window.getSelection()?.selectAllChildren(fallback)
    }
  })

  const canvas = $('card')
  const ctx = canvas.getContext('2d')
  if (!ctx?.roundRect) return
  drawCard(ctx, card)
  canvas.setAttribute('aria-label', `RelDoc · Android · ${card.title} · ${card.result} · ${card.url}`)
  canvas.hidden = $('downloadCard').hidden = false
  $('downloadCard').addEventListener('click', () => {
    try {
      const link = document.createElement('a')
      link.href = canvas.toDataURL('image/png')
      link.download = tr('reldoc-challenge.png', 'reto-reldoc.png')
      link.click()
    } catch {
      notice.textContent = tr('PNG unavailable. Copy the result instead.', 'PNG no disponible. Copia el resultado.')
    }
  })
}

function feedback () {
  const solved = result === 'correct'
  const tips = {
    select: tr('Select an answer first.', 'Elige una respuesta primero.'),
    present: tr('Both builds deliver the file here. Inspect another device.', 'Ambas versiones entregan el archivo. Revisa otro perfil.'),
    runtime: tr('This check reads APK files. Did it run the app?', 'La prueba lee los APK. ¿Ejecutó la aplicación?'),
    oldBuild: tr('Compare the last two rows of library results.', 'Compara las dos últimas filas de resultados de la biblioteca.'),
    invalid: tr('Use digits only, from 0 to 100000.', 'Usa solo dígitos, de 0 a 100000.'),
    low: tr('At least one download exceeds this limit. Check the longest bar.', 'Alguna descarga supera este límite. Mira la barra más larga.'),
    high: tr('All four pass, but you can lower the limit. Find the largest increase.', 'Los cuatro pasan, pero puedes reducir el límite. Busca el mayor aumento.')
  }
  const reasons = [
    tr(`Correct. ARMv7 lost the file and the estimated download shrank by ${measures.before - measures.broken} bytes.`, `Correcto. ARMv7 perdió el archivo y la descarga estimada bajó ${measures.before - measures.broken} bytes.`),
    tr('Correct. Packaging is fixed. RelDoc did not run the app.', 'Correcto. Se reparó el paquete. RelDoc no ejecutó la aplicación.'),
    tr('Exactly. One byte less would block both ARM64 profiles.', 'Exacto. Con un byte menos fallarían ambos perfiles ARM64.')
  ]
  $('response').classList.toggle('success', solved)
  $('response').textContent = solved ? reasons[index] : tips[result] || ''
  $('submit').textContent = index === steps.length ? tr('Play again', 'Repetir el reto')
    : solved ? (index === 2 ? tr('See results', 'Ver resultados') : tr('Next step', 'Continuar'))
      : [tr('Flag this profile','Marcar este perfil'), tr('Check answer','Comprobar'), tr('Check limit','Comprobar límite')][index]
  if (solved) {
    for (const el of $('task').querySelectorAll('input, .choice')) el.disabled = true
    for (const el of $('progress').children) {
      if (el.hasAttribute('aria-current')) el.classList.add('done')
    }
  }
}

function draw () {
  $('progress').innerHTML = stepsText().map((label, i) =>
    `<li ${i < index ? 'class="done"' : i === index ? 'aria-current="step"' : ''}><b>${i < index ? '✓' : i + 1}</b>${label}</li>`).join('')
  const renderStep = [inspect, verify, size, complete][index]
  renderStep()
  feedback()
}

function start () {
  index = 0
  picked = original[0].id
  decision = result = ''
  budget = String(defaultLimit)
  draw()
}

$('task').addEventListener('submit', event => {
  event.preventDefault()
  if (index === steps.length) {
    start()
  } else if (result === 'correct') {
    index++
    result = ''
    draw()
  } else {
    result = check(steps[index], [picked, decision, budget][index])
    feedback()
    if (result === 'correct') $('submit').focus()
    return
  }
  $('exhibitTitle').setAttribute('tabindex', '-1')
  $('exhibitTitle').focus({ preventScroll: true })
  $('workspace').scrollIntoView({ block: 'nearest' })
})
$('restart').addEventListener('click', start)
$('language').addEventListener('click', () => {
  spanish = !spanish
  if (spanish) url.searchParams.set('lang', 'es')
  else url.searchParams.delete('lang')
  history.replaceState(null, '', url)
  translate()
  draw()
})
$('copy').addEventListener('click', async () => {
  try {
    await navigator.clipboard.writeText($('prompt').textContent)
    $('notice').textContent = tr('Copied.', 'Copiado.')
  } catch {
    window.getSelection().selectAllChildren($('prompt'))
    $('notice').textContent = tr('Copy the selected text.', 'Copia el texto seleccionado.')
  }
})
translate()
start()
$('workspace').hidden = false
