def icon(d):
    return ('<svg width="20" height="20" viewBox="0 0 24 24" fill="none" '
            'stroke="currentColor" stroke-width="1.8" stroke-linecap="round" '
            'stroke-linejoin="round" aria-hidden="true"><path d="'+d+'"/></svg>')


ICONS = {
    'arrow': icon('M4 12h16m-6-6 6 6-6 6'),
    'search': icon('M17 10a7 7 0 1 1-14 0 7 7 0 0 1 14 0Zm-2 5 6 6'),
    'menu': icon('M3 6h18M3 12h18M3 18h18'),
    'moon': icon('M20 14A9 9 0 0 1 10 3a9 9 0 1 0 10 11Z'),
    'cursor': icon('M4 3l16 8-7 2-2 7Z'),
    'github': icon('M9 21v-3c0-1 .4-1.6 1-2-4 0-7-2-7-6 0-1 .4-2.4 1.4-3.5'
                   'C4 5 4 4 4.4 3l4 1.6c2-.7 5.2-.7 7.2 0L19.6 3c.4 1 .4 2 0 3.5'
                   'C20.6 7.6 21 9 21 10c0 4-3 6-7 6 .6.4 1 1 1 2v3M9 19c-4 1-4-3-6-3'),
}
ICONS['copy'] = ('<button class="copy" aria-label="Copy code">'
                 + icon('M8 8h12v13H8zM4 16V3h12') + '</button>')
