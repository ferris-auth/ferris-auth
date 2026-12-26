// Node 24. Render only this small, reviewed Markdown subset.
import { readFileSync, mkdirSync, writeFileSync, copyFileSync } from 'node:fs'
const read = name => readFileSync(name, 'utf8')
const escape = s => s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')
const ids = ['index','setup','client','api','username','passkey','2fa','last-login-method',
  'organization','admin','api-key','jwt','mcp','phone-number','agent-auth']
const groups = {index:'Get Started',client:'Concepts',username:'Plugins', 'phone-number':'Limitations'}
const pages = ids.map(id => {
  const [title,...lines] = read('pages/'+id+'.md').trim().split('\n')
  if (!/^# [\w -]+$/.test(title)) throw Error(id)
  return {id,title:title.slice(2),body:lines.join('\n').trim()}
})
function render(block, prefix) {
  if (block.startsWith('```')) {
    if (!/^```(sh|rust|js)\n[^\x60]+\n```$/.test(block)) throw Error('code')
    return '<pre tabindex="0"><code>'+escape(block.split('\n').slice(1,-1).join('\n'))+'</code></pre>'
  }
  const html = escape(block)
    .replace(/\[([^\[\]]+)\]\((jwt|mcp)\.md\)/g,'<a href="'+prefix+'$2/">$1</a>')
    .replace(/\[([^\[\]]+)\]\(\.\.\/plugins\/mcp\.md\)/g,'<a href="'+prefix+'mcp/">$1</a>')
    .replace(/\[([^\[\]]+)\]\(\.\.\/\.\.\/content\/docs\/concepts\/client\.md\)/g,
      '<a href="'+prefix+'client/">$1</a>')
    .replace(/\[([^\[\]]+)\]\((https:\/\/better-auth\.com\/docs\/plugins\/(?:jwt|mcp|oauth-provider))\)/g,'<a href="$2">$1</a>')
    .replace(/\[([^\[\]]+)\]\((https:\/\/github\.com\/better-auth\/[a-zA-Z0-9./_-]+)\)/g,'<a href="$2">$1</a>')
    .replace(/\*\*(.+?)\*\*/g,'<strong>$1</strong>')
    .replace(/`([^`]+)`/g,'<code>$1</code>')
  if (/^(?:- |1\. )/.test(html)) {
    const tag = html.startsWith('- ') ? 'ul' : 'ol'
    const items = html.split(/^(?:- |\d+\. )/m).slice(1)
    return '<'+tag+'>'+items.map(x=>'<li>'+x.trim()+'</li>').join('')+'</'+tag+'>'
  }
  if (html.startsWith('## ')) return '<h2>'+html.slice(3)+'</h2>'
  return '<p>'+html+'</p>'
}
mkdirSync('dist')
copyFileSync('style.css','dist/style.css')
const licenses=['LICENSE','LICENSE-BETTER-AUTH.md'].map(read).join('\n')
writeFileSync('dist/licenses.txt',licenses)
for (const page of pages) {
  const prefix = page.id==='index' ? './' : '../'
  const nav = pages.map(({id,title}) =>
    (groups[id] ? '<small>'+groups[id]+'</small>' : '')+
    '<a '+(id===page.id?'aria-current="page" ':'')+
    'href="'+prefix+(id==='index'?'':id+'/')+'">'+title+'</a>').join('')
  const dir = page.id==='index'?'dist':'dist/'+page.id
  if (dir!=='dist') mkdirSync(dir)
  writeFileSync(dir+'/index.html',`<!doctype html><html lang="en"><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>${page.title} · Ferris Auth</title><link rel="stylesheet" href="${prefix}style.css">
<header><a href="${prefix}"><b aria-hidden="true">fa</b> Ferris Auth</a><span>1.7.32</span></header>
<div><nav aria-label="Guides">${nav}</nav><main>
<small>Rust guide / ${page.id==='index'?'Overview':page.title}</small>
<h1>${page.title}</h1>${page.body.split(/\n\n+/).map(block=>render(block,prefix)).join('\n')}
<footer>Independent Rust port · <a href="${prefix}licenses.txt">MIT licenses and attribution</a></footer>
</main></div></html>`)
}
