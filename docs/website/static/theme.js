function attachTheme(browser = globalThis) {
  const { document, window } = browser
  const root = document.documentElement
  const prefersDark = browser.matchMedia('(prefers-color-scheme: dark)')
  let themeMode = 'system'
  try {
    const saved = browser.localStorage.getItem('theme')
    if (saved === 'dark' || saved === 'light') themeMode = saved
  } catch {}

  function applyTheme() {
    const appearance = themeMode === 'system' ? (prefersDark.matches ? 'dark' : 'light') : themeMode
    root.dataset.theme = appearance
    for (const icon of document.querySelectorAll('[data-brand-icon]')) {
      icon.setAttribute(icon.tagName === 'LINK' ? 'href' : 'src', '/assets/wheel/' + appearance + '.svg')
    }
    window.dispatchEvent(new Event('themechange'))
  }
  prefersDark.addEventListener('change', applyTheme)
  applyTheme()

  // Set the root theme above before paint, then bind controls after parsing.
  document.addEventListener('DOMContentLoaded', () => {
    const theme = document.querySelector('#theme')
    theme.value = themeMode
    theme.onchange = () => {
      themeMode = theme.value
      try { browser.localStorage.setItem('theme', themeMode) } catch {}
      applyTheme()
    }
    applyTheme()
  }, { once: true })
}

if (typeof module === 'object') module.exports = attachTheme
else attachTheme()
