// Real Chromium, local repository files only. No server or external page requests.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { after, before, test } from 'node:test'
import { chromium } from 'playwright-core'
import axe from 'axe-core'
import { exportDemo } from '../../docs/demo/model.js'
import { openDemo } from './page.mjs'

let browser
before(async () => {
  browser = await chromium.launch({
    headless: true,
    ...(process.env.RELDOC_BROWSER
      ? { executablePath: process.env.RELDOC_BROWSER }
      : { channel: process.platform === 'win32' ? 'msedge' : 'chrome' })
  })
  console.log('Chromium', browser.version(), 'axe', axe.version)
})
after(async () => { await browser?.close() })

async function pageFor (t, path, width, lang) {
  const page = await browser.newPage({ viewport: { width, height: width < 600 ? 640 : 900 }, reducedMotion: 'reduce' })
  const errors = []
  page.on('pageerror', e => errors.push(e.message))
  t.after(async () => {
    await page.close()
    assert.deepEqual(errors, [])
  })
  await openDemo(page, path, lang)
  await page.addScriptTag({ content: axe.source })
  return page
}

async function checkPage (page, locale, stage) {
  await page.evaluate(() => document.fonts.ready)
  assert.equal(await page.locator('html').getAttribute('lang'), locale)
  assert.equal(await page.locator('html').getAttribute('dir'), locale === 'ar' ? 'rtl' : 'ltr')
  assert.equal(await page.locator('#preview').isVisible(), locale !== 'en')
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)
  assert.ok(overflow <= 1, stage + ' width overflow ' + overflow)
  // A workspace with overflow:hidden can crop a control without widening the page.
  const clipped = await page.locator('a, button, input, select, summary').evaluateAll(controls => {
    return controls.filter(el => {
      const box = el.getBoundingClientRect()
      if (!box.height || getComputedStyle(el).visibility === 'hidden') return false
      if (box.left < -1 || box.right > innerWidth + 1) return true
      if (el.clientWidth && el.scrollWidth > el.clientWidth + 1) return true
      for (let parent = el.parentElement; parent; parent = parent.parentElement) {
        if (getComputedStyle(parent).overflowX === 'visible') continue
        const left = parent.getBoundingClientRect().left + parent.clientLeft
        if (box.left < left - 1 || box.right > left + parent.clientWidth + 1) return true
      }
      return false
    }).map(el => el.id || el.outerHTML.slice(0, 90))
  })
  assert.deepEqual(clipped, [], stage + ' clipped controls')
  if (locale === 'ar') {
    const unisolated = await page.evaluate(() => {
      const errors = []
      const text = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT)
      while (text.nextNode()) {
        const node = text.currentNode
        if (!/\.(aab|apk|so|json|txt)\b|--[a-z]/.test(node.data)) continue
        const technical = node.parentElement.closest('bdi, [dir="ltr"]')
        if (!technical || getComputedStyle(technical).direction !== 'ltr') errors.push(node.data)
      }
      return errors
    })
    assert.deepEqual(unisolated, [], stage + ' technical text must be isolated left to right')
  }
  const profile = page.locator('#armv7-es, [data-device="armv7-es"]')
  if (await profile.isVisible()) {
    const name = { en: 'Spanish', es: 'Español', ar: 'الإسبانية' }[locale]
    assert.match(await profile.ariaSnapshot(), new RegExp('button "ARMv7,? ' + name))
  }
  const issues = await page.evaluate(async () => {
    const results = await window.axe.run(document, {
      runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'] }
    })
    return results.violations.map(v => [v.id, ...v.nodes.slice(0, 4).map(n => n.target.join(' ') + ' ' + n.failureSummary)])
  })
  assert.deepEqual(issues, [], stage)
  const snapshot = await page.locator('#language').ariaSnapshot()
  assert.ok(snapshot.includes({ en: 'Language', es: 'Idioma', ar: 'اللغة' }[locale]), snapshot)
}

async function checkInstall (page, locale) {
  const release = page.locator('#release')
  assert.ok(await release.isVisible())
  assert.equal(await release.getAttribute('href'), 'releases/0.5.0/' + (locale === 'en' ? '' : '?lang=' + locale))
  const link = page.locator('.install')
  const target = locale === 'en' ? '#install-from-source' : '/blob/main/docs/' + locale + '.md'
  assert.ok(await link.isVisible())
  assert.equal(await link.getAttribute('href'), 'https://github.com/DattaDhebe/reldoc' + target)
}

// Reach controls with Tab, verifying a visible focus indicator and accessible
// name rather than simulating a click or programmatically forcing focus.
async function tabTo (page, selector) {
  for (let i = 0; i < 36; ++i) {
    if (await page.locator(selector).evaluate(el => document.activeElement === el)) {
      const focus = await page.locator(selector).evaluate(el => {
        const s = getComputedStyle(el)
        return el.matches(':focus-visible') &&
          ((s.outlineStyle !== 'none' && s.outlineWidth !== '0px') || s.boxShadow !== 'none')
      })
      assert.ok(focus, 'Missing focus indicator on ' + selector)
      assert.match(await page.locator(selector).ariaSnapshot(), /"[^"]+"/)
      return
    }
    await page.keyboard.press('Tab')
  }
  assert.fail('Cannot reach ' + selector + ' using Tab')
}

async function enter (page, selector) {
  await tabTo(page, selector)
  await page.keyboard.press('Enter')
}

// Read the browser's computed accessibility tree, including descriptions and
// live-region properties that a text-only snapshot does not expose.
async function accessible (page, selector) {
  const cdp = await page.context().newCDPSession(page)
  try {
    const { root } = await cdp.send('DOM.getDocument')
    const { nodeId } = await cdp.send('DOM.querySelector', { nodeId: root.nodeId, selector })
    const { nodes: [node] } = await cdp.send('Accessibility.getPartialAXTree', { nodeId, fetchRelatives: false })
    assert.ok(node && !node.ignored, selector + ' unavailable to assistive technology')
    return {
      role: node.role.value,
      description: node.description?.value,
      ...Object.fromEntries(node.properties.map(p => [p.name, p.value.value]))
    }
  } finally {
    await cdp.detach()
  }
}

async function replaceText (page, value) {
  await page.keyboard.press('ControlOrMeta+a')
  await page.keyboard.insertText(value)
}

for (const [locale, tag] of [['en', 'ja-JP'], ['es', 'ES_mx'], ['ar', 'ar-EG']]) {
  for (const width of [320, 1280]) {
    test('demo ' + tag + ' ' + width, async t => {
      const page = await pageFor(t, '/', width, tag)
      await checkPage(page, locale, 'compare')
      await checkInstall(page, locale)
      const exit = () => page.locator('#exit').innerText()
      assert.equal(await exit(), 'exit 1')
      await enter(page, '#modes [data-mode="verify"]')
      assert.equal(await exit(), 'exit 0')
      const live = await accessible(page, '#outcome')
      assert.equal(live.role, 'status')
      assert.equal(live.live, 'polite')
      assert.equal(live.atomic, true)
      const spoken = await page.locator('#outcome').innerText()
      assert.ok(spoken.includes('exit 0') && spoken.includes(await page.locator('#finding').innerText()))
      await checkPage(page, locale, 'verify')
      await enter(page, '#modes [data-mode="size"]')
      await tabTo(page, '#exact')
      await replaceText(page, locale === 'ar' ? '٦٦٣٩٥' : '66395')
      assert.equal(await exit(), 'exit 1')
      await page.keyboard.press('ControlOrMeta+a')
      await page.keyboard.insertText(locale === 'ar' ? '۶۶۳۹۶' : '66396')
      assert.equal(await exit(), 'exit 0')
      await replaceText(page, '70000')
      const action = await page.locator('#action').ariaSnapshot()
      assert.ok(action.includes({ en: 'below the minimum', es: 'menos que el mínimo', ar: 'أقل من الحدّ الأدنى' }[locale]), action)
      await enter(page, '#action')
      assert.equal(await page.locator('#exact').inputValue(), '66395')
      assert.equal(await exit(), 'exit 1')
      await enter(page, '#action')
      assert.equal(await exit(), 'exit 0')
      await enter(page, '#show')
      assert.equal(await page.locator('#show').getAttribute('aria-expanded'), 'true')
      assert.equal(await page.locator('#command').getAttribute('dir'), 'ltr')
      if (locale !== 'en') assert.ok((await page.locator('#command').textContent()).includes('--locale ' + locale))
      await checkPage(page, locale, 'budget and instructions')
      const download = page.waitForEvent('download')
      await enter(page, '#export')
      const exported = JSON.parse(readFileSync(await (await download).path()))
      assert.deepEqual(exported, exportDemo('size', 66396))
      await page.locator('#language').selectOption(locale === 'ar' ? 'en' : 'ar')
      await checkInstall(page, locale === 'ar' ? 'en' : 'ar')
      assert.equal(await exit(), 'exit 0')
      assert.equal(await page.locator('html').getAttribute('dir'), locale === 'ar' ? 'ltr' : 'rtl')
    })

    test('invalid budget and keyboard recovery ' + tag + ' ' + width, async t => {
      const page = await pageFor(t, '/', width, tag)
      await enter(page, '#modes [data-mode="size"]')
      await tabTo(page, '#exact')
      await replaceText(page, '70000')
      await replaceText(page, locale === 'ar' ? '١٠٠٬٠٠٠' : '100,000')
      const alert = await accessible(page, '#invalid')
      assert.equal(alert.role, 'alert')
      assert.equal(alert.live, 'assertive')
      const control = await accessible(page, '#exact')
      assert.equal(control.invalid, 'true')
      assert.equal(control.description, await page.locator('#invalid').innerText())
      assert.ok(control.description.includes({ en: 'whole number', es: 'número entero', ar: 'عددًا صحيحًا' }[locale]))
      await page.keyboard.press('Tab')
      assert.ok(await page.locator('#range').evaluate(el => document.activeElement === el))
      for (const id of ['exit', 'outcome', 'score']) assert.equal(await page.locator('#' + id).textContent(), '')
      for (const id of ['show', 'export']) assert.ok(await page.locator('#' + id).isDisabled())
      await checkPage(page, locale, 'invalid input')
      await enter(page, '#action')
      assert.equal(await page.locator('#exact').inputValue(), '70000')
      assert.equal(await page.locator('#exit').innerText(), 'exit 0')
      assert.equal(await page.locator('#invalid').textContent(), '')
      assert.ok(await page.locator('#export').isEnabled())
    })

    test('challenge ' + tag + ' ' + width, async t => {
      const page = await pageFor(t, '/challenge/', width, tag)
      await checkPage(page, locale, 'challenge')
      const advance = async () => {
        await enter(page, '#submit')
        assert.ok(await page.locator('#submit').evaluate(el => document.activeElement === el))
        await page.keyboard.press('Enter')
        assert.ok(await page.locator('#exhibitTitle').evaluate(el => document.activeElement === el))
        const heading = await accessible(page, '#exhibitTitle')
        assert.ok(heading.description.includes(await page.locator('#question').textContent()))
      }
      await enter(page, '#submit')
      const response = await accessible(page, '#response')
      assert.equal(response.live, 'polite')
      assert.equal(response.atomic, true)
      assert.equal((await accessible(page, '#submit')).description, await page.locator('#response').innerText())
      assert.ok((await page.locator('#response').innerText()).includes({ en: 'another device', es: 'otro perfil', ar: 'جهازًا آخر' }[locale]))
      await enter(page, '[data-device="armv7-es"]')
      await advance()
      await checkPage(page, locale, 'challenge proof')
      await tabTo(page, 'input[name=proof]:first-of-type >> nth=0')
      for (let n = 0; n < 3 && !(await page.locator('[value=delivery]').isChecked()); n++) {
        await page.keyboard.press('ArrowDown')
      }
      assert.ok(await page.locator('[value=delivery]').isChecked())
      await advance()
      await tabTo(page, '#bytes')
      await replaceText(page, '100001')
      await page.keyboard.press('Enter')
      const invalid = await accessible(page, '#bytes')
      assert.equal(invalid.invalid, 'true')
      assert.equal(invalid.description, await page.locator('#budgetNote').innerText())
      assert.ok(await page.locator('#bytes').evaluate(el => document.activeElement === el))
      await replaceText(page, '66395')
      await page.keyboard.press('Enter')
      assert.ok((await page.locator('#response').innerText()).includes({ en: 'Download growth', es: 'aumento de la descarga', ar: 'زيادة حجم التنزيل' }[locale]))
      await replaceText(page, locale === 'ar' ? '٦٦٣٩٦' : '66396')
      await checkPage(page, locale, 'challenge budget')
      await advance()
      await checkPage(page, locale, 'completion')
      assert.ok(await page.locator('#downloadCard').isVisible())
      await enter(page, '#restart')
      assert.ok(await page.locator('[data-device="armv7-es"]').isVisible())
    })
  }
}
