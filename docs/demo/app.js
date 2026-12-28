import { review, defaultLimit, requiredLimit, measures, builds, cli, budgetPolicy, exportDemo } from './model.js'
import { bindLanguage, readLimit } from './language.js'

const $ = id => document.getElementById(id)
const icon = name => `<svg aria-hidden="true"><use href="#${name}"/></svg>`
const install = document.querySelector('.install')
const sourceInstall = install.href
let tr, fmt, language
const bytes = n => fmt(n) + ' B'
let mode = 'compare'
let selected = measures.profile
let limit = defaultLimit

function translate (copy) {
  ({ tr, fmt, language } = copy)
  document.title = tr('RelDoc · Interactive Android release demo', 'RelDoc · Demo interactiva de versiones Android', 'RelDoc · عرض تفاعلي لفحص إصدارات Android')
  $('headline').innerHTML = tr('Would you <em>ship</em> this build?', '¿<em>Publicarías</em> esta versión?', 'هل <em>تنشر</em> هذا الإصدار؟')
  $('modes').setAttribute('aria-label', tr('Demo checks', 'Pruebas de la demo', 'فحوص العرض التفاعلي'))
  $('reset').setAttribute('aria-label', tr('Reset demo', 'Reiniciar demo', 'إعادة ضبط العرض'))
  $('range').setAttribute('aria-label', tr('Adjust growth limit in bytes', 'Ajustar el límite de aumento en bytes', 'ضبط حدّ الزيادة بالبايت'))
  document.querySelector('[data-copy="policy"]').setAttribute('aria-label', tr('Copy policy', 'Copiar política', 'نسخ السياسة'))
  document.querySelector('[data-copy="command"]').setAttribute('aria-label', tr('Copy CLI command', 'Copiar comando CLI', 'نسخ أمر التشغيل'))
  $('min').textContent = bytes(0)
  $('max').textContent = bytes(100000)
  document.querySelector('.brand').href = './' + copy.query
  document.querySelector('.challenge-link').href = 'challenge/' + copy.query
  $('release').href = 'releases/0.5.0/' + copy.query
  const guide = 'https://github.com/DattaDhebe/reldoc/blob/main/docs/' + tr('android', 'es', 'ar') + '.md'
  document.querySelector('.docs').href = guide
  install.href = copy.lang === 'en' ? sourceInstall : guide
  render()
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
      <span class="marker" style="inset-inline-start:${pct(limit)}"></span>
      </span><b dir="ltr">${row.delta ? '+' : ''}${bytes(row.delta)}</b>${position(row.pass)}</span>`
  }
  const checkpoints = [true, !row.missing]
  if (mode === 'verify') checkpoints.push(true)
  const points = checkpoints.map((pass, i) =>
    `<span class="point">${i ? '<span class="link"></span>' : ''}${position(pass)}</span>`)
  return `<span class="path" aria-hidden="true">${points.join('')}</span>`
}

function drawRows (rows, invalid) {
  const count = rows.filter(r => r.pass).length
  const score = tr(`${count}/4 passed`, `${count}/4 aprobados`, `نجح ${fmt(count)} من ٤`)
  $('score').innerHTML = invalid ? '' : `<span class="meter" aria-hidden="true">${rows.map(r => `<i class="${r.pass ? 'ok' : 'bad'}"></i>`).join('')}</span>${score}`
  const files = builds[mode]
  $('columns').innerHTML = `<span>${tr('Device', 'Dispositivo', 'الجهاز')}</span>` + (mode === 'size'
    ? `<span class="axis">${tr('Download growth', 'Aumento de descarga', 'زيادة حجم التنزيل')}<small>${tr('│ Limit', '│ Límite', '│ الحدّ')}</small></span>`
    : `<span class="path">${files.map(file => `<span dir="ltr">${file}</span>`).join('')}</span>`)

  // Keep the buttons in the DOM when the selection or budget changes.
  for (const row of rows) {
    let button = $(row.id)
    if (!button) {
      button = document.createElement('button')
      button.id = row.id
      button.className = 'device'
      button.setAttribute('aria-controls', 'inspector')
      button.addEventListener('click', () => {
        selected = row.id
        render()
      })
      $('rows').append(button)
    }
    const match = row.id === selected
    const result = mode === 'size' ? tr(`+${bytes(row.delta)}`, `+${bytes(row.delta)}`, `زيادة قدرها ${fmt(row.delta)} بايت`)
      : row.state === 'missing' ? tr('Missing library', 'Falta la biblioteca', 'المكتبة مفقودة')
        : row.state === 'restored' ? tr('Library restored', 'Biblioteca restaurada', 'استُعيدت المكتبة') : tr('Library present', 'Biblioteca presente', 'المكتبة موجودة')
    button.setAttribute('aria-pressed', String(match))
    const label = [row.cpu, language(row), result]
    if (!invalid) label.push(row.pass ? tr('Pass', 'Aprobado', 'نجح الفحص') : tr('Fail', 'Falló', 'فشل الفحص'))
    button.setAttribute('aria-label', label.join(', '))
    button.classList.toggle('failed', !invalid && !row.pass)
    button.innerHTML = `<span class="profile"><span class="phone" aria-hidden="true"></span>
      <span><b dir="ltr">${row.cpu}</b><small>${language(row)}</small></span></span>
      ${invalid ? `<span aria-hidden="true" dir="ltr">+${bytes(row.delta)}</span>` : graph(row)}${icon('chevron')}`
  }
}

function showDetail (row, exitCode) {
  const failed = exitCode === 1
  const budget = mode === 'size'
  const selectedLabel = `<bdi dir="ltr">${row.cpu}</bdi> · ${language(row)}`
  $('badge').className = failed ? 'bad' : 'ok'
  $('badge').innerHTML = icon(failed ? 'cross' : 'check') +
    (failed ? tr('Check failed', 'Falló la prueba', 'فشل الفحص') : tr('Check passed', 'Prueba superada', 'نجح الفحص'))
  $('exit').textContent = 'exit ' + exitCode
  let headline, explanation, evidence, action
  if (budget) {
    headline = failed ? tr('Over budget', 'Límite superado', 'تجاوز الحدّ') : tr('Within budget', 'Dentro del límite', 'ضمن الحدّ')
    const extra = requiredLimit - limit
    explanation = failed
      ? tr(`Download growth exceeds the limit by ${bytes(extra)} on each ARM64 device.`, `El aumento de la descarga supera el límite en ${bytes(extra)} en cada dispositivo ARM64.`, `تتجاوز زيادة حجم التنزيل الحدّ بمقدار ${fmt(extra)} بايت لكل من جهازي ARM64.`)
      : tr(`The largest increase is ${bytes(requiredLimit)}. An exact match passes.`, `El mayor aumento es de ${bytes(requiredLimit)}. Igualar el límite es válido.`, `أكبر زيادة هي ${fmt(requiredLimit)} بايت. ينجح الفحص إذا ساوت الزيادة الحدّ.`)
    evidence = `<div class="metrics"><b>${selectedLabel}</b><span dir="ltr">${bytes(row.before)} → ${bytes(row.after)}</span></div>`
    action = failed ? tr('Set exact passing limit', 'Usar el límite mínimo', 'اضبط الحدّ الأدنى للنجاح') : tr('Try one byte below the minimum', 'Probar un byte menos que el mínimo', 'جرّب بايتًا واحدًا أقل من الحدّ الأدنى')
  } else {
    const missing = row.state === 'missing'
    const restored = row.state === 'restored'
    if (missing) {
      headline = tr('Missing library', 'Falta una biblioteca', 'المكتبة مفقودة')
      explanation = tr('The app bundle contains libvoice.so, but the APKs delivered to this ARMv7 profile leave it out.', 'El paquete contiene libvoice.so, pero los APK de este perfil ARMv7 omiten el archivo.', 'تحتوي حزمة التطبيق على <bdi>libvoice.so</bdi>، لكن ملفات APK المختارة لجهاز ARMv7 لا تتضمن هذه المكتبة.')
    } else if (restored) {
      headline = tr('Library restored', 'Biblioteca restaurada', 'استُعيدت المكتبة')
      explanation = tr('The rebuilt APKs include libvoice.so again. On a real device, test that the app loads it and plays audio.', 'Los APK corregidos vuelven a incluir libvoice.so. En un dispositivo real, comprueba que la app carga la biblioteca y reproduce audio.', 'عادت مكتبة <bdi>libvoice.so</bdi> إلى ملفات APK بعد إعادة البناء. تأكّد على جهاز حقيقي من أن التطبيق يحمّلها ويشغّل الصوت.')
    } else {
      headline = tr('Library present', 'Biblioteca presente', 'المكتبة موجودة')
      explanation = failed
        ? tr('This profile still receives libvoice.so. Select ARMv7 to see why the release check failed.', 'Este perfil recibe libvoice.so. Selecciona ARMv7 para ver por qué falló la prueba.', 'ما زال هذا الجهاز يتلقّى مكتبة <bdi>libvoice.so</bdi>. اختر ARMv7 لمعرفة سبب فشل فحص الإصدار.')
        : tr('This profile received libvoice.so in all three builds. The ARMv7 package now includes it too.', 'Este perfil recibió libvoice.so en las tres versiones. El paquete ARMv7 también la incluye ahora.', 'تلقّى هذا الجهاز مكتبة <bdi>libvoice.so</bdi> في الإصدارات الثلاثة. تتضمنها حزمة ARMv7 الآن أيضًا.')
    }
    evidence = `<div class="evidence">
      <div>${icon('chip')} <strong>${selectedLabel}</strong><small dir="ltr">API ${row.sdk} · ${row.dpi} dpi</small></div>
      <code dir="ltr">lib/${row.abi}/libvoice.so</code>
    </div>`
    action = mode === 'compare' ? tr('Verify fixed build', 'Verificar la corrección', 'تحقّق من الإصلاح') : tr('Try a size budget', 'Probar un límite', 'جرّب حدًّا للحجم')
  }
  $('detail').innerHTML = `<h2 id="finding">${headline}</h2><p>${explanation}</p>${evidence}`
  $('budget').hidden = !budget
  $('action').querySelector('span').textContent = action
}

function render () {
  const { rows, exitCode } = review(mode, limit)
  const invalid = mode === 'size' && readLimit($('exact').value) === null
  $('workspace').dataset.mode = mode
  for (const button of document.querySelectorAll('[data-mode].scenario')) {
    button.setAttribute('aria-pressed', String(button.dataset.mode === mode))
  }
  drawRows(rows, invalid)
  // Never present the previous limit as the verdict for invalid input, even
  // when the user tabs away to read the instructions or switches languages.
  $('show').disabled = $('export').disabled = invalid
  if (invalid) {
    toggleInstructions(false)
    $('badge').textContent = $('exit').textContent = ''
    $('badge').className = ''
    $('detail').innerHTML = '<h2 id="finding">' + tr('Check the limit', 'Revisa el límite', 'راجع الحدّ') + '</h2>'
    $('action').querySelector('span').textContent = tr('Restore last valid limit', 'Restaurar el último límite válido', 'استعد آخر حدّ صالح')
    $('exact').setAttribute('aria-invalid', 'true')
    $('exact').setAttribute('aria-describedby', 'invalid')
  } else {
    $('exact').removeAttribute('aria-invalid')
    $('exact').removeAttribute('aria-describedby')
    showDetail(rows.find(row => row.id === selected), exitCode)
  }
  // Keep the live regions mounted. Rewriting the selected profile's entire
  // evidence on every keystroke used to repeat filenames and estimates.
  const warning = invalid ? tr('Enter a whole number from 0 to 100000 bytes.', 'Usa un número entero entre 0 y 100000 bytes.', 'أدخل عددًا صحيحًا بين ٠ و١٠٠٠٠٠ بايت.') : ''
  const outcome = invalid ? '' : ['badge', 'exit', 'finding', 'score'].map(id => $(id).textContent).join(' · ')
  if ($('outcome').textContent !== outcome) $('outcome').textContent = outcome
  if ($('invalid').textContent !== warning) $('invalid').textContent = warning
  $('command').textContent = cli(mode) + tr('', ' --locale es', ' --locale ar')
  $('policyBlock').hidden = mode !== 'size'
  $('policy').textContent = JSON.stringify(budgetPolicy(limit))
  $('copyNotice').textContent = ''
  $('hint').innerHTML = mode === 'size'
    ? tr('Estimated change from good.aab to growth.aab.', 'Cambio estimado entre good.aab y growth.aab.', 'التغيّر المقدّر من <bdi>good.aab</bdi> إلى <bdi>growth.aab</bdi>.')
    : tr('Select a profile to inspect its results.', 'Selecciona un perfil para ver los detalles.', 'اختر ملف تعريف جهاز للاطّلاع على نتائجه.')
}

function setLimit (value) {
  limit = value
  $('exact').value = $('range').value = String(limit)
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
  if (mode === 'size' && readLimit($('exact').value) === null) setLimit(limit)
  else if (mode === 'size') setLimit(limit < requiredLimit ? requiredLimit : requiredLimit - 1)
  else switchMode(mode === 'compare' ? 'verify' : 'size')
})
$('range').addEventListener('input', event => setLimit(event.target.valueAsNumber))
$('exact').addEventListener('input', event => {
  const value = readLimit(event.target.value)
  if (value !== null) {
    limit = value
    $('range').value = String(limit)
  }
  render()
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
      $('copyNotice').textContent = tr('Copied.', 'Copiado.', 'تم النسخ.')
    } catch {
      const selection = window.getSelection()
      selection.selectAllChildren(content)
      $('copyNotice').textContent = tr('Copy the selected text manually.', 'Copia el texto seleccionado.', 'انسخ النص المحدّد يدويًا.')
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
$('exact').value = $('range').value = String(defaultLimit)
bindLanguage(translate)
$('fallback').hidden = true
$('workspace').hidden = false
