import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {appendFileSync,mkdtempSync,readFileSync,rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import test from 'node:test'
import {fileURLToPath} from 'node:url'

test('the standalone site renders only reviewed flat links', async () => {
  const staging = mkdtempSync(join(tmpdir(),'ferris-site-'))
  const original = process.cwd()
  try {
    const source = join(staging,'source')
    const exporter = fileURLToPath(new URL('../../../scripts/export_docs.py',import.meta.url))
    execFileSync('/usr/bin/python3',['-IB',exporter,source])
    const malformed = '['.repeat(8192) + 'unclosed'
    appendFileSync(join(source,'pages','index.md'),[
      '', '', '[JWT](jwt.md) and [MCP](mcp.md)',
      '[Provider](https://better-auth.com/docs/plugins/oauth-provider)',
      '[Source](https://github.com/better-auth/better-auth)',
      '[Unknown](unknown.md) and [Untrusted](javascript:alert)', malformed, '',
    ].join('\n'))
    process.chdir(source)
    await import('../../site/build.mjs')
    const html = readFileSync(join(source,'dist','index.html'),'utf8')
    assert.match(html,/<a href="\.\/jwt\/">JWT<\/a>/)
    assert.match(html,/<a href="\.\/mcp\/">MCP<\/a>/)
    assert.ok(html.includes('<a href="https://better-auth.com/docs/plugins/oauth-provider">Provider</a>'))
    assert.ok(html.includes('<a href="https://github.com/better-auth/better-auth">Source</a>'))
    assert.ok(html.includes('[Unknown](unknown.md) and [Untrusted](javascript:alert)'))
    assert.ok(html.includes(malformed))
    assert.ok(!html.includes('href="javascript:'))
    const api = readFileSync(join(source,'dist','api','index.html'),'utf8')
    const client = readFileSync(join(source,'dist','client','index.html'),'utf8')
    assert.ok(api.includes('<a href="../client/">official Better Auth client</a>'))
    assert.ok(client.includes('<a href="../mcp/">MCP</a>'))
  } finally {
    process.chdir(original)
    rmSync(staging,{recursive:true,force:true})
  }
})

test('the homepage quickstart wraps code instead of requiring keyboard scroll', () => {
  const read = name => readFileSync(new URL(name, import.meta.url), 'utf8')
  const home = read('../templates/home.html')
  const css = read('../static/landing.css')
  assert.match(home, /<pre class="quickstart-code"><code>/)
  assert.doesNotMatch(home, /<pre[^>]*tabindex/)
  assert.match(css, /\.quickstart-code\{white-space:pre-wrap;overflow-wrap:anywhere\}/)
})
