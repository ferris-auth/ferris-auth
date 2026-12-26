from html import escape
import re
from icons import ICONS


def inline(text, route=lambda name: '/docs/' + name + '/'):
    def sub(m):
        if m[1]:
            return '<code>' + m[1] + '</code>'
        if m[2]:
            return '<strong>' + m[2] + '</strong>'
        url = m[4]
        local = {'jwt.md': 'jwt', 'mcp.md': 'mcp', '../plugins/mcp.md': 'mcp',
                 '../../content/docs/concepts/client.md': 'client'}
        if url in local:
            url = route(local[url])
        elif not re.fullmatch(r'https://(?:github\.com/better-auth/|better-auth\.com/docs/)[\w./-]+', url):
            raise ValueError('Review new documentation link')
        return '<a href="' + url + '">' + m[3] + '</a>'

    return re.sub(r'`([^`]+)`|\*\*(.+?)\*\*|\[([^\]]+)\]\(([^)]+)\)', sub, escape(text))


def block(text, route):
    if text.startswith('```'):
        parts = text.splitlines()
        if parts[0] not in ('```rust', '```sh', '```js') or parts[-1] != '```':
            raise ValueError('Review code block')
        code = escape('\n'.join(parts[1:-1]))
        return ('<div class="editor"><div class="row">' + parts[0][3:] + ICONS['copy'] +
                '</div><pre tabindex="0"><code>' + code + '</code></pre></div>')
    if text.startswith('## '):
        return '<h2>' + inline(text[3:], route) + '</h2>'
    if text.startswith(('- ', '1. ')):
        tag = 'ol' if text[0] == '1' else 'ul'
        items = re.split(r'^(?:- |\d+\. )', text, flags=re.M)[1:]
        return '<'+tag+'>'+''.join('<li>'+inline(x.strip(), route)+'</li>' for x in items)+'</'+tag+'>'
    return '<p>' + inline(text, route) + '</p>'


def article(slug, doc, version, *, historic=False, published=False, route=None):
    title, body = doc.split('\n', 1)
    if not re.fullmatch(r'# [\w -]+', title):
        raise ValueError('Unexpected title')
    if slug == 'setup' and historic and published:
        body = body.replace('The port is not published on crates.io. ', '')
        body = (f'Install this release from crates.io.\n\n```sh\ncargo add ferris-auth@={version}\n'
                '```\n\n' + body.strip())
    if slug == 'setup' and not historic:
        body = body.replace('For an exact pin, use the command in the release notes.',
                            f'For an exact pin, use `cargo add ferris-auth@={version}`.', 1)
        quickstart = ('## Run the quickstart\n\n'
                      'To try the example without an existing app, clone the matching release.\n\n'
                      f'```sh\ngit clone --branch v{version} --depth 1 '
                      'https://github.com/ferris-auth/ferris-auth.git\ncd ferris-auth\n'
                      'cargo run --locked --example quickstart\n```\n\n')
        body = body.replace('## Check the build', quickstart+'## Check the build', 1)
    if slug == 'index' and not historic:
        title = '# Overview'
    parts, lines, code = [], [], False
    for line in body.strip().splitlines()+['']:
        if line.startswith('```'):
            code = not code
        if line or code:
            lines.append(line)
        elif lines:
            parts.append('\n'.join(lines))
            lines.clear()
    if code:
        raise ValueError('Unclosed code fence')
    return title[2:], body, '\n'.join(block(x, route or (lambda name: '/docs/' + name + '/')) for x in parts)
