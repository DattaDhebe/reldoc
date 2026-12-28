// The AT-SPI client is a separate, running instance of GNOME Orca. Only
// speech generated after each keyboard interaction counts as evidence.
import assert from 'node:assert/strict'
import { closeSync, fstatSync, openSync, readSync } from 'node:fs'
import { join } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { chromium } from 'playwright-core'
import { openDemo } from './page.mjs'

const dir = process.env.HOME
assert.ok(/^\/tmp\/reldoc-reader\.[A-Za-z0-9]{10}$/.test(dir), 'Run bash scripts/browser/orca.sh')
const log = openSync(join(dir, 'orca.log'), 'r')
const normalize = value => value.normalize('NFD').replace(/[\p{M}\p{P}\p{Cf}]/gu, '').replace(/\s+/g, ' ').trim().toLowerCase()
const checks = [
  ['en', 'Verify fix', 'Library restored', 'Flag this profile', 'Both builds deliver'],
  ['es', 'Verificar', 'Biblioteca restaurada', 'Marcar este perfil', 'Ambas versiones entregan'],
  ['ar', 'تحقّق', 'استُعيدت المكتبة', 'حدّد هذا الجهاز', 'يتلقّى هذا الجهاز الملف']
]

async function announce (label, phrase, action) {
  // Let announcements triggered by the previous action drain before marking.
  await delay(350)
  let pos = fstatSync(log).size
  await action()
  let text = ''
  let partial = ''
  const buffer = Buffer.alloc(64 * 1024)
  const decoder = new TextDecoder()
  const deadline = Date.now() + 8000
  while (Date.now() < deadline) {
    const size = readSync(log, buffer, 0, buffer.length, pos)
    if (!size) {
      await delay(100)
      continue
    }
    pos += size
    const lines = (partial + decoder.decode(buffer.subarray(0, size), { stream: true })).split('\n')
    partial = lines.pop()
    for (const line of lines) {
      const spoken = line.match(/SPEECH OUTPUT: '(.+?)'(?:\s|$)/)
      if (!spoken) continue
      text = (text + ' ' + spoken[1]).slice(-2000)
      if (normalize(text).includes(normalize(phrase))) {
        console.log(label, 'Orca announced', phrase)
        return
      }
    }
  }
  assert.fail(label + (text ? ' heard other speech but missed ' : ' heard no Orca speech for ') + phrase)
}

async function tabTo (page, selector) {
  for (let count = 0; count < 25; count++) {
    await page.keyboard.press('Tab')
    await delay(120)
    if (await page.locator(selector).evaluate(el => document.activeElement === el)) return
  }
  assert.fail('Tab did not reach ' + selector)
}

const browser = await chromium.launch({
  headless: false,
  ...(process.env.RELDOC_BROWSER ? { executablePath: process.env.RELDOC_BROWSER } : { channel: 'chrome' }),
  args: ['--force-renderer-accessibility', '--disable-background-networking', '--no-first-run']
})
console.log('Chromium', browser.version())
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, reducedMotion: 'reduce' })
  for (const [lang, verify, restored, flag, wrong] of checks) {
    await openDemo(page, '/', lang)
    await page.bringToFront()
    await delay(1200)
    await announce(lang + ' demo focus', verify, () => tabTo(page, '[data-mode="verify"]'))
    await announce(lang + ' demo result', restored, () => page.keyboard.press('Enter'))
    assert.equal(await page.locator('#exit').innerText(), 'exit 0')
    await openDemo(page, '/challenge/', lang)
    await delay(1200)
    await announce(lang + ' challenge focus', flag, () => tabTo(page, '#submit'))
    await announce(lang + ' challenge correction', wrong, () => page.keyboard.press('Enter'))
    assert.ok((await page.locator('#response').innerText()).includes(wrong))
  }
} finally {
  closeSync(log)
  await browser.close()
}
