import { review, defaultLimit, measures, requiredLimit } from '../demo/model.js'
import { bindLanguage, readLimit } from '../demo/language.js'
import { check } from './check.js'
import { completion, drawCard } from './card.js'

const $ = id => document.getElementById(id)
const steps = ['inspect', 'verify', 'budget']
const original = review('compare').rows
const restored = review('verify').rows.find(row => row.id === measures.profile)
let tr, fmt, language, lang
let index, picked, decision, budget, result
const stepsText = () => [tr('Inspect', 'Inspección', 'الفحص'), tr('Verify', 'Verificación', 'التحقّق'), tr('Budget', 'Límite', 'الحدّ')]
const heading = title => '<h2 id="exhibitTitle" tabindex="-1" aria-describedby="question ask">' + title + '</h2>'
const tag = (pass, text) => `<b class="${pass ? 'ok' : 'bad'}">${text}</b>`
const status = found => tag(found, found ? tr('Present', 'Presente', 'موجودة') : tr('Missing', 'Ausente', 'مفقودة'))
const path = row => 'lib/' + row.abi + '/libvoice.so'

function translate (copy) {
  ({ tr, fmt, language, lang } = copy)
  document.title = tr('RelDoc · Android release challenge', 'RelDoc · Reto de lanzamiento de Android', 'RelDoc · تحدّي إصدار Android')
  $('progress').setAttribute('aria-label', tr('Challenge progress', 'Progreso del reto', 'التقدّم في التحدّي'))
  $('demo').href = document.querySelector('.brand').href = '../' + copy.query
  $('prompt').innerHTML = tr(
    'In a local RelDoc checkout, read docs/evidence/windows-2026-12-27.txt. Identify the profile, library path and selected APKs for the missing library. Cite the verification result and say what still needs a device test. For the separate growth.aab comparison, calculate the smallest passing per-device growth limit in bytes. Show what happens one byte below it. Use only the recorded evidence.',
    'En una copia local de RelDoc, lee docs/evidence/windows-2026-12-27.txt. Identifica el perfil, la ruta de la biblioteca ausente y los APK seleccionados. Cita el resultado de la verificación y di qué falta probar en un dispositivo. Para la comparación independiente con growth.aab, calcula el límite mínimo de aumento en bytes por perfil. Explica qué pasa con un byte menos. Usa solo los resultados registrados.',
    'اقرأ الملف <bdi>docs/evidence/windows-2026-12-27.txt</bdi> في نسخة محلية من مستودع RelDoc. حدّد ملف تعريف الجهاز المتأثر ومسار المكتبة المفقودة وملفات APK المختارة. اذكر نتيجة التحقّق وما يحتاج إلى اختبار على جهاز حقيقي. في المقارنة المنفصلة مع <bdi>growth.aab</bdi>، احسب أصغر حدّ لزيادة حجم التنزيل بالبايت يسمح بنجاح الفحص لكل جهاز. وضّح ما يحدث عند خفض الحدّ بايتًا واحدًا. استخدم النتائج المسجّلة فقط.'
  )
  $('notice').textContent = ''
  draw()
}

function inspect () {
  $('question').textContent = tr('Which device lost the library?', '¿A qué dispositivo le falta la biblioteca?', 'أيّ جهاز فقد المكتبة؟')
  $('ask').innerHTML = tr('Inspect each profile. Flag the one that no longer receives libvoice.so in its APKs.', 'Revisa los perfiles y marca el que ya no recibe libvoice.so en sus APK.', 'افحص كل ملف تعريف وحدّد الجهاز الذي لم يعد يتلقّى مكتبة <bdi>libvoice.so</bdi> ضمن ملفات APK.')
  $('exhibit').innerHTML = heading(tr('Choose a device', 'Elige un dispositivo', 'اختر جهازًا')) +
    '<p>' + tr('The bundle contains the audio library. Each device gets a different selection of files.', 'El paquete contiene la biblioteca de audio. Cada dispositivo recibe una selección de archivos.', 'تحتوي الحزمة على مكتبة الصوت. يتلقّى كل جهاز مجموعة مختلفة من الملفات.') + '</p>' +
    '<div class="devices-grid">' + original.map(row =>
      `<button type="button" class="choice" data-device="${row.id}" aria-controls="files"><span class="phone" aria-hidden="true"></span>
       <span><bdi dir="ltr">${row.cpu}</bdi><small>${language(row)}</small></span></button>`).join('') + '</div>' +
    '<p id="spec" dir="ltr"></p>'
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
  $('files').innerHTML = `<code dir="ltr">${path(row)}</code>
    <div class="readout"><bdi>good.aab</bdi> ${status(true)}</div>
    <div class="readout"><bdi>broken.aab</bdi> ${status(row.pass)}</div>`
}

function verify () {
  $('question').textContent = tr('What does the fix prove?', '¿Qué demuestra la corrección?', 'ماذا يثبت الإصلاح؟')
  $('ask').textContent = tr('The rebuilt package passed verification. Choose the claim supported by these results.', 'La nueva compilación pasó la verificación. Elige la conclusión que respaldan los datos.', 'اجتازت الحزمة التحقّق بعد إعادة بنائها. اختر الاستنتاج الذي تدعمه هذه النتائج.')
  $('exhibit').innerHTML = heading(`<bdi dir="ltr">${restored.cpu}</bdi> · ${language(restored)}`) +
    `<div class="trace"><code dir="ltr">${path(restored)}</code><code dir="ltr">${measures.splits.join(' + ')}</code></div>
    <div class="stage"><bdi>good.aab</bdi> ${status(true)}</div>
    <div class="stage"><bdi>broken.aab</bdi> ${status(false)}</div>
    <div class="stage"><bdi>fixed.aab</bdi> ${status(restored.pass)}</div>
    <div class="stage"><code dir="ltr">reldoc verify</code> ${tag(restored.pass, 'exit ' + review('verify').exitCode)}</div>`
  const options = [
    ['playback', tr('Audio playback works on every phone.', 'El audio funciona en todos los teléfonos.', 'يعمل الصوت على جميع الهواتف.')],
    ['delivery', tr('The library is back. Playback still needs a device test.', 'La biblioteca volvió. Falta probar el audio en un dispositivo.', 'عادت المكتبة. لا يزال تشغيل الصوت يحتاج إلى اختبار على جهاز حقيقي.')],
    ['blocked', tr('The rebuild is still missing the file.', 'A la nueva compilación aún le falta el archivo.', 'لا يزال الملف مفقودًا بعد إعادة البناء.')]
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
  const limit = readLimit(budget)
  const valid = limit !== null
  const { rows } = review('size', limit ?? defaultLimit)
  $('gauges').innerHTML = rows.map(row =>
    `<div class="gauge"><div class="result"><b><bdi dir="ltr">${row.cpu}</bdi> · ${language(row)}</b><span dir="ltr">+${fmt(row.delta)} B</span></div>
      <span class="track" aria-hidden="true"><span class="bar ${!valid || row.pass ? 'ok' : 'bad'}" style="width:${row.delta / 1000}%"></span>
      ${valid ? '<span class="marker" style="inset-inline-start:' + limit / 1000 + '%"></span>' : ''}</span></div>`).join('')
  const count = rows.filter(r => r.pass).length
  $('budgetNote').textContent = valid
    ? tr(`${count}/4 profiles within budget`, `${count}/4 perfiles dentro del límite`, `${fmt(count)} من ٤ أجهزة ضمن الحدّ`)
    : tr('Enter a whole number from 0 to 100000.', 'Introduce un número entero entre 0 y 100000.', 'أدخل عددًا صحيحًا بين ٠ و١٠٠٠٠٠.')
  $('bytes').setAttribute('aria-invalid', String(!valid))
}

function size () {
  $('question').textContent = tr('What’s the tightest budget?', '¿Cuál es el límite mínimo?', 'ما أصغر حدّ ممكن؟')
  $('ask').textContent = tr('Set the smallest limit that passes all four profiles. Each device has its own allowance. A tie passes.', 'Fija el menor límite que admita los cuatro perfiles. Se aplica por dispositivo y la igualdad es válida.', 'اختر أصغر حدّ يسمح بنجاح الفحص للأجهزة الأربعة. يُطبَّق الحدّ على كل جهاز على حدة، وينجح الفحص إذا ساوت الزيادة الحدّ.')
  $('exhibit').innerHTML = heading(tr('Download growth', 'Aumento de descarga', 'زيادة حجم التنزيل')) +
    '<p>' + tr('Separate build · good.aab → growth.aab. The vertical mark shows your limit.', 'Prueba independiente · good.aab → growth.aab. La marca vertical indica tu límite.', 'مقارنة منفصلة بين <bdi dir="ltr">good.aab → growth.aab</bdi>. يشير الخط العمودي إلى الحدّ الذي اخترته.') + '</p><div id="gauges"></div>'
  $('controls').innerHTML = `<label for="bytes">${tr('Growth limit in bytes (no separators)', 'Límite de aumento en bytes (sin separadores)', 'حدّ الزيادة بالبايت (دون فواصل)')}</label>
    <span dir="ltr"><input id="bytes" type="text" inputmode="numeric" autocomplete="off" aria-describedby="budgetNote" dir="ltr"> B</span>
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
  const card = completion(lang)
  $('exhibit').innerHTML = heading(tr('Your release review', 'Tu revisión', 'نتائج مراجعتك للإصدار')) +
    '<canvas id="card" width="1200" height="630" role="img" hidden></canvas>' +
    [tr('ARMv7 lost libvoice.so', 'ARMv7 perdió libvoice.so', 'فقد جهاز ARMv7 مكتبة <bdi>libvoice.so</bdi>'), tr('The rebuild restored the file', 'La nueva compilación restauró el archivo', 'عاد الملف بعد إعادة البناء'),
      tr('Minimum growth limit', 'Límite mínimo', 'أصغر حدّ للزيادة') + ' · <bdi dir="ltr">' + fmt(requiredLimit) + ' B</bdi>'].map(text =>
      `<div class="summary-line"><span>${text}</span><b aria-hidden="true">✓</b></div>`).join('')
  $('question').textContent = card.result
  $('ask').textContent = tr('You caught the missing library, checked the fix and set the exact budget. Next, test loading and playback on a real device before shipping.', 'Detectaste la biblioteca ausente, verificaste la corrección y fijaste el límite exacto. Prueba la carga y la reproducción en un dispositivo real antes de publicar.', 'اكتشفت المكتبة المفقودة وتحقّقت من الإصلاح وضبطت الحدّ بدقّة. اختبر تحميل المكتبة وتشغيل الصوت على جهاز حقيقي قبل النشر.')
  $('controls').innerHTML = `<div class="share">
    <button type="button" id="downloadCard" hidden>${tr('Download PNG', 'Descargar PNG', 'تنزيل صورة PNG')}</button>
    <button type="button" id="copyResult">${tr('Copy result and link', 'Copiar resultado y enlace', 'نسخ النتيجة والرابط')}</button>
  </div>
  <p id="shareNotice" role="status"></p>
  <p id="shareText" hidden></p>`
  const notice = $('shareNotice')
  const fallback = $('shareText')
  $('copyResult').addEventListener('click', async () => {
    try {
      await navigator.clipboard.writeText(card.message)
      fallback.hidden = true
      notice.textContent = tr('Copied. No answers included.', 'Copiado sin las respuestas.', 'نُسخت النتيجة دون الإجابات.')
    } catch {
      notice.textContent = tr('Copy this text to share your result.', 'Copia el texto para compartir tu resultado.', 'انسخ هذا النص لمشاركة نتيجتك.')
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
      link.download = tr('reldoc-challenge.png', 'reto-reldoc.png', 'تحدي-RelDoc.png')
      link.click()
    } catch {
      notice.textContent = tr('PNG unavailable. Copy the result instead.', 'PNG no disponible. Copia el resultado.', 'تعذّر تنزيل صورة PNG. يمكنك نسخ النتيجة.')
    }
  })
}

function feedback () {
  const solved = result === 'correct'
  const tips = {
    select: tr('Select an answer first.', 'Elige una respuesta primero.', 'اختر إجابة أولًا.'),
    present: tr('Both builds deliver the file here. Inspect another device.', 'Ambas versiones entregan el archivo. Revisa otro perfil.', 'يتلقّى هذا الجهاز الملف في كلا الإصدارين. افحص جهازًا آخر.'),
    runtime: tr('This check reads APK files. Did it run the app?', 'La prueba lee los APK. ¿Ejecutó la aplicación?', 'يقرأ الفحص ملفات APK. هل شغّل التطبيق؟'),
    oldBuild: tr('Compare the last two rows of library results.', 'Compara las dos últimas filas de resultados de la biblioteca.', 'قارن آخر صفّين من نتائج فحص المكتبة.'),
    invalid: tr('Use digits only, from 0 to 100000.', 'Usa solo dígitos, de 0 a 100000.', 'استخدم الأرقام فقط، من ٠ إلى ١٠٠٠٠٠.'),
    low: tr('Download growth exceeds this limit on at least one device. Find the largest increase.', 'El aumento de la descarga supera el límite en al menos un dispositivo. Busca el mayor aumento.', 'تجاوزت زيادة حجم التنزيل الحدّ لجهاز واحد على الأقل. ابحث عن أكبر زيادة.'),
    high: tr('All four pass, but you can lower the limit. Find the largest increase.', 'Los cuatro pasan, pero puedes reducir el límite. Busca el mayor aumento.', 'نجح الفحص للأجهزة الأربعة، ويمكنك خفض الحدّ. ابحث عن أكبر زيادة.')
  }
  const reasons = [
    tr(`Correct. ARMv7 lost the file and the estimated download shrank by ${measures.before - measures.broken} bytes.`, `Correcto. ARMv7 perdió el archivo y la descarga estimada bajó ${measures.before - measures.broken} bytes.`, `صحيح. فقد جهاز ARMv7 الملف وانخفض حجم التنزيل المقدّر بمقدار ${fmt(measures.before - measures.broken)} بايت.`),
    tr('Correct. Packaging is fixed. RelDoc did not run the app.', 'Correcto. Se reparó el paquete. RelDoc no ejecutó la aplicación.', 'صحيح. أُصلحت الحزمة، ولم يشغّل RelDoc التطبيق.'),
    tr('Exactly. One byte less would block both ARM64 profiles.', 'Exacto. Con un byte menos fallarían ambos perfiles ARM64.', 'صحيح. خفض الحدّ بايتًا واحدًا يمنع الإصدار لكلا جهازي ARM64.')
  ]
  $('response').classList.toggle('success', solved)
  $('response').textContent = solved ? reasons[index] : tips[result] || ''
  $('submit').textContent = index === steps.length ? tr('Play again', 'Repetir el reto', 'أعد التحدّي')
    : solved ? (index === 2 ? tr('See results', 'Ver resultados', 'عرض النتائج') : tr('Next step', 'Continuar', 'الخطوة التالية'))
      : [tr('Flag this profile', 'Marcar este perfil', 'حدّد هذا الجهاز'), tr('Check answer', 'Comprobar', 'تحقّق من الإجابة'), tr('Check limit', 'Comprobar límite', 'تحقّق من الحدّ')][index]
  if (solved) {
    for (const el of $('task').querySelectorAll('input, .choice')) el.disabled = true
    for (const el of $('progress').children) {
      if (el.hasAttribute('aria-current')) el.classList.add('done')
    }
  }
}

function draw () {
  $('progress').innerHTML = stepsText().map((label, i) =>
    `<li ${i < index ? 'class="done"' : i === index ? 'aria-current="step"' : ''}><b aria-hidden="true">${i < index ? '✓' : fmt(i + 1)}</b>${label}</li>`).join('')
  const renderStep = [inspect, verify, size, complete][index]
  renderStep()
  feedback()
}

function resetAnswers () {
  index = 0
  picked = original[0].id
  decision = result = ''
  budget = String(defaultLimit)
}

function showStep () {
  draw()
  $('exhibitTitle').focus()
}

$('task').addEventListener('submit', event => {
  event.preventDefault()
  if (index === steps.length) {
    resetAnswers()
  } else if (result === 'correct') {
    index++
    result = ''
  } else {
    result = check(steps[index], [picked, decision, budget][index])
    feedback()
    if (result === 'correct') $('submit').focus()
    return
  }
  showStep()
})
$('restart').addEventListener('click', () => {
  resetAnswers()
  showStep()
})
$('copy').addEventListener('click', async () => {
  try {
    await navigator.clipboard.writeText($('prompt').textContent)
    $('notice').textContent = tr('Copied.', 'Copiado.', 'تم النسخ.')
  } catch {
    window.getSelection().selectAllChildren($('prompt'))
    $('notice').textContent = tr('Copy the selected text.', 'Copia el texto seleccionado.', 'انسخ النص المحدّد.')
  }
})
resetAnswers()
bindLanguage(translate)
$('workspace').hidden = false
