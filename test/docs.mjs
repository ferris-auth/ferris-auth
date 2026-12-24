// Run with Playwright installed separately. Inspect a disposable static build.
import {readFileSync,readdirSync,realpathSync,mkdtempSync,rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {execFileSync} from 'node:child_process'
import {join,relative,isAbsolute} from 'node:path'
import {pathToFileURL,fileURLToPath} from 'node:url'
import {strict as assert} from 'node:assert'
const {chromium}=await import(process.env.PLAYWRIGHT_MODULE || 'playwright')
const sandbox=mkdtempSync(join(tmpdir(),'ferris-docs-'))
let browser
try {
  const source=join(sandbox,'site')
  const exporter=fileURLToPath(new URL('../scripts/export_docs.py',import.meta.url))
  execFileSync('/usr/bin/python3',['-IB',exporter,source])
  execFileSync(process.execPath,['build.mjs'],{cwd:source})
  const root=realpathSync(join(source,'dist'))
  function siteFile(path) {
    const file=realpathSync(path)
    const location=relative(root,file)
    assert(location && !isAbsolute(location) && location.split(/[\\/]/)[0]!=='..')
    return file
  }
  const pages=['',...readdirSync(root,{withFileTypes:true}).filter(d=>d.isDirectory()).map(d=>d.name)]
  assert.equal(pages.length,14)
  browser=await chromium.launch({executablePath:process.env.CHROME_BIN})
  const page=await browser.newPage({offline:true})
  for(const name of pages){
    const file=siteFile(join(root,name,'index.html'))
    const html=readFileSync(file,'utf8')
    assert(!/privatedevelopment|privatehosting|opendatacenter|gitea|<script|\x60\x60\x60/i.test(html))
    await page.goto(pathToFileURL(file).href)
    assert.equal(await page.locator('nav a').count(),14)
    for(const href of await page.locator('[href]').evaluateAll(nodes=>nodes.map(n=>n.href))){
      if(href.startsWith('https://github.com/better-auth/')) continue
      if(['jwt','mcp','oauth-provider'].some(x=>href==='https://better-auth.com/docs/plugins/'+x)) continue
      assert(href.startsWith(pathToFileURL(root+'/').href))
      readFileSync(siteFile(fileURLToPath(href.endsWith('/')?href+'index.html':href)))
    }
    for(const width of [320,375,430,1280]){
      await page.setViewportSize({width,height:800})
      assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),name)
      assert(await page.locator('h1').evaluate(h=>Number.parseFloat(getComputedStyle(h).fontSize)>=36))
    }
  }
  console.log('14 pages and all links passed at 4 widths')
} finally {
  try { await browser?.close() }
  finally { rmSync(sandbox,{recursive:true,force:true}) }
}
