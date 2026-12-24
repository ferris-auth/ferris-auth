// Run with Playwright installed separately. Inspect a disposable static build.
import {readFileSync,readdirSync} from 'node:fs'
import {resolve} from 'node:path'
import {pathToFileURL} from 'node:url'
import {strict as assert} from 'node:assert'
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE || 'playwright')
const root=resolve(process.argv[2])
const pages=['',...readdirSync(root,{withFileTypes:true}).filter(d=>d.isDirectory()).map(d=>d.name)]
assert.equal(pages.length,14)
const browser=await chromium.launch({executablePath:process.env.CHROME_BIN})
try {
  const page=await browser.newPage({offline:true})
  for(const name of pages){
    const file=resolve(root,name,'index.html')
    const html=readFileSync(file,'utf8')
    assert(!/privatedevelopment|privatehosting|opendatacenter|gitea|<script|\x60\x60\x60/i.test(html))
    await page.goto(pathToFileURL(file).href)
    assert.equal(await page.locator('nav a').count(),14)
    for(const href of await page.locator('[href]').evaluateAll(nodes=>nodes.map(n=>n.href))){
      if(href.startsWith('https://github.com/better-auth/')) continue
      if(['jwt','mcp','oauth-provider'].some(x=>href==='https://better-auth.com/docs/plugins/'+x)) continue
      assert(href.startsWith(pathToFileURL(root+'/').href))
      readFileSync(new URL(href.endsWith('/')?href+'index.html':href))
    }
    for(const width of [320,375,430,1280]){
      await page.setViewportSize({width,height:800})
      assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),name)
      assert(await page.locator('h1').evaluate(h=>parseFloat(getComputedStyle(h).fontSize)>=36))
    }
  }
  console.log('14 pages and all links passed at 4 widths')
} finally { await browser.close() }
