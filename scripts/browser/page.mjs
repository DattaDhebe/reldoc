import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const docs = fileURLToPath(new URL('../../docs/', import.meta.url))
const origin = 'https://reldoc.test'
const routed = new WeakSet()

function localAsset (route) {
  const url = new URL(route.request().url())
  const path = url.pathname.replace(/\/$/, '/index.html')
  if (url.origin !== origin || !/^\/(?:(?:demo|challenge)\/)?[\w-]+\.(?:js|css|html|woff|svg)$/.test(path)) {
    return route.abort()
  }
  return route.fulfill({ path: join(docs, path) })
}

// Route the real demo assets locally for both browser and Orca checks.
export async function openDemo (page, path, lang) {
  page.setDefaultTimeout(8000)
  if (!routed.has(page)) {
    await page.route('**/*', localAsset)
    routed.add(page)
  }
  await page.goto(origin + path + '?lang=' + lang)
  await page.locator('#workspace').waitFor({ state: 'visible' })
}
