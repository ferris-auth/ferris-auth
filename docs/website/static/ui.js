function attachUi(browser = globalThis) {
  const { document, window } = browser
  const $ = selector => document.querySelector(selector)
  for (const toggle of document.querySelectorAll('[aria-controls]')) {
    const nav = document.getElementById(toggle.getAttribute('aria-controls'))
    toggle.onclick = () => toggle.setAttribute('aria-expanded', nav.classList.toggle('open'))
    document.addEventListener('keydown', e => {
      if (e.key === 'Escape' && nav.classList.contains('open')) toggle.click()
    })
  }
  for (const button of document.querySelectorAll('.copy')) {
    const code = button.closest('.editor,.terminal').querySelector('code')
    const icon = button.firstChild
    button.onclick = async () => {
      try {
        await browser.navigator.clipboard.writeText(code.textContent)
        button.textContent = '✓'
        button.dataset.ok = ''
        button.setAttribute('aria-label','Copied')
        browser.setTimeout(() => {
          button.replaceChildren(icon)
          delete button.dataset.ok
          button.setAttribute('aria-label','Copy code')
        }, 1800)
      } catch {
        window.getSelection().selectAllChildren(code)
      }
    }
  }
  const dialog = $('dialog'), input = $('#query'), results = $('#results')
  let docs
  function search() {
    if (!docs) return
    results.replaceChildren()
    const q = input.value.trim().toLowerCase()
    const score = row => row.title.toLowerCase().includes(q) ? 0 : 1
    for (const {title,text,url} of [...docs].sort((a,b)=>score(a)-score(b))) {
      const at = text.toLowerCase().indexOf(q)
      if (at < 0 && !title.toLowerCase().includes(q)) continue
      const a = document.createElement('a'), span = document.createElement('span')
      a.href = url
      a.textContent = title
      const start = Math.max(at-32,0)
      span.textContent = (start?'…':'') + text.slice(start,start+116).replace(/[`*#]/g,'')
      a.append(span)
      results.append(a)
    }
    if (!results.childElementCount) results.textContent = 'No matching guides.'
  }
  input.oninput = search
  $('#find').onclick = async () => {
    dialog.showModal()
    input.select()
    try {
      results.textContent = 'Loading guides…'
      docs ??= await (await browser.fetch(dialog.dataset.search || '/search.json')).json()
      search()
    } catch { results.textContent = 'Search unavailable. Browse the Docs menu.' }
  }
  dialog.onclick = e => { if (e.target === dialog) dialog.close() }
  document.addEventListener('keydown', e => {
    if (dialog.open) {
      if (e.target === input && e.key === 'Enter') results.firstElementChild?.click()
      if (!['ArrowDown','ArrowUp'].includes(e.key)) return
      const choices = [input, ...results.querySelectorAll('a')]
      const i = choices.indexOf(e.target)
      e.preventDefault()
      choices[(i + choices.length + (e.key === 'ArrowDown'?1:-1)) % choices.length].focus()
    } else if (e.key === '/' || ((e.metaKey || e.ctrlKey) && e.key === 'k')) {
      e.preventDefault()
      $('#find').click()
    }
  })
}

if (typeof module === 'object') module.exports = attachUi
else attachUi()
