const root = document.documentElement
const prefersDark = matchMedia('(prefers-color-scheme: dark)')
let themeMode = 'system'
try {
  const saved = localStorage.getItem('theme')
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
