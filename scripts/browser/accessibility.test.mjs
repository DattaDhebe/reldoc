// Real Chromium, local repository files only. No server or external page requests.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { after, before, test } from 'node:test'
import { chromium } from 'playwright-core'
import axe from 'axe-core'
import { exportDemo } from '../../docs/demo/model.js'

const docs = fileURLToPath(new URL('../../docs/', import.meta.url))
const origin = 'https://reldoc.test'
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
  page.setDefaultTimeout(8000)
  const errors = []
  page.on('pageerror', e => errors.push(e.message))
  t.after(async () => {
    await page.close()
    assert.deepEqual(errors, [])
  })
  await page.route('**/*', route => {
    const url = new URL(route.request().url())
    const path = url.pathname.replace(/\/$/, '/index.html')
    if (url.origin !== origin || !/^\/(?:(?:demo|challenge)\/)?[\w-]+\.(?:js|css|html|woff|svg)$/.test(path)) {
      return route.abort()
    }
    return route.fulfill({ path: join(docs, path) })
  })
  await page.goto(origin + path + '?lang=' + lang)
  await page.locator('#workspace').waitFor({ state: 'visible' })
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
      await checkPage(page, locale, 'verify')
      await enter(page, '#modes [data-mode="size"]')
      await tabTo(page, '#exact')
      await page.keyboard.press('ControlOrMeta+a')
      await page.keyboard.insertText(locale === 'ar' ? '٦٦٣٩٥' : '66395')
      assert.equal(await exit(), 'exit 1')
      await page.keyboard.press('ControlOrMeta+a')
      await page.keyboard.insertText(locale === 'ar' ? '۶۶۳۹۶' : '66396')
      assert.equal(await exit(), 'exit 0')
      await page.keyboard.press('ControlOrMeta+a')
      await page.keyboard.insertText('70000')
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

    test('challenge ' + tag + ' ' + width, async t => {
      const page = await pageFor(t, '/challenge/', width, tag)
      await checkPage(page, locale, 'challenge')
      const advance = async () => {
        await enter(page, '#submit')
        assert.ok(await page.locator('#submit').evaluate(el => document.activeElement === el))
        await page.keyboard.press('Enter')
        assert.ok(await page.locator('#exhibitTitle').evaluate(el => document.activeElement === el))
      }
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
      await page.keyboard.press('ControlOrMeta+a')
      await page.keyboard.insertText(locale === 'ar' ? '٦٦٣٩٦' : '66396')
      await checkPage(page, locale, 'challenge budget')
      await advance()
      await checkPage(page, locale, 'completion')
      assert.ok(await page.locator('#downloadCard').isVisible())
      await enter(page, '#restart')
      assert.ok(await page.locator('[data-device="armv7-es"]').isVisible())
    })
  }
}
