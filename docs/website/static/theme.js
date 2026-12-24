const root = document.documentElement
root.dataset.theme = matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light'
try { root.dataset.theme = localStorage.getItem('theme') || root.dataset.theme } catch {}
