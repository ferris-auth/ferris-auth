from html import escape
import re
from icons import ICONS


SOURCES = {
    '../../../organization-review.md': 'blob/main/docs/organization-review.md',
    '../../../team-selection.md': 'blob/main/docs/team-selection.md',
    '../../../../packages/passkey/src': 'tree/main/packages/passkey/src',
    '../../../../packages/passkey/src/host.rs': 'blob/main/packages/passkey/src/host.rs',
    '../../../../packages/ferris-auth/src/auth/identity/passkeys.rs':
        'blob/main/packages/ferris-auth/src/auth/identity/passkeys.rs',
}


def inline(text):
    def sub(m):
        if m[1]:
            return '<code>' + m[1] + '</code>'
        if m[2]:
            return '<strong>' + m[2] + '</strong>'
        url = m[4]
        if url in ('jwt.md', 'mcp.md'):
            url = '/docs/' + url[:-3] + '/'
        elif url in SOURCES:
            url = "https://github.com/ferris-auth/ferris-auth/" + SOURCES[url]
        elif not re.fullmatch(r'https://(?:github\.com/better-auth/|better-auth\.com/docs/)[\w./-]+', url):
            raise ValueError('Review new documentation link')
        return '<a href="' + url + '">' + m[3] + '</a>'

    return re.sub(r'`([^`]+)`|\*\*(.+?)\*\*|\[([^\]]+)\]\(([^)]+)\)', sub, escape(text))


def block(text):
    if text.startswith('```'):
        parts = text.splitlines()
        if parts[0] not in ('```rust', '```sh') or parts[-1] != '```':
            raise ValueError('Review code block')
        code = escape('\n'.join(parts[1:-1]))
        return ('<div class="editor"><div class="row">' + parts[0][3:] + ICONS['copy'] +
                '</div><pre tabindex="0"><code>' + code + '</code></pre></div>')
    if text.startswith('## '):
        return '<h2>' + inline(text[3:]) + '</h2>'
    if text.startswith(('- ', '1. ')):
        tag = 'ol' if text[0] == '1' else 'ul'
        items = re.split(r'^(?:- |\d+\. )', text, flags=re.M)[1:]
        return '<'+tag+'>'+''.join('<li>'+inline(x.strip())+'</li>' for x in items)+'</'+tag+'>'
    return '<p>' + inline(text) + '</p>'


def article(slug, doc, version):
    title, body = doc.split('\n', 1)
    if not re.fullmatch(r'# [\w -]+', title):
        raise ValueError('Unexpected title')
    if slug == 'setup':
        if body.strip().startswith('Choose the latest published prerelease'):
            body = body.strip().split('\n\n', 1)[1]
        old = 'The port is not published on crates.io.'
        body = body.replace(old + ' ', '')
        if 'not published' in body:
            raise ValueError('Review changed installation text')
        body = (f'Install the published crate and import it as `ferris_auth`.\n\n```sh\n'
                f'cargo add ferris-auth@={version}\n```\n\n'
                '## Run the quickstart\n\n'
                'To try the example without an existing app, clone the matching release.\n\n'
                f'```sh\ngit clone --branch v{version} --depth 1 '
                'https://github.com/ferris-auth/ferris-auth.git\ncd ferris-auth\n'
                'cargo run --locked --example quickstart\n```\n\n' + body.strip())
    if slug == 'index':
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
    return title[2:], body, '\n'.join(block(x) for x in parts)
