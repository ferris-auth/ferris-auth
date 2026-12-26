"""Shared assertions for the disposable edition fixture."""
import json
from contextlib import contextmanager
from unittest.mock import patch
from archives import Release
from check_editions import editions
from source import HOME
from guides import url


RELEASE = Release('v1.7.32-rust.99', '1' * 40, HOME+'/releases/tag/v1.7.32-rust.99')
OLDER = Release('v1.7.32-rust.98', '3' * 40, HOME+'/releases/tag/v1.7.32-rust.98')


@contextmanager
def archive_fixture():
    def snapshot(release):
        return ({
            'index': '# Archived overview\n\nOriginal edition.',
            **({'jwt': '# Historical JWT\n\nSee [MCP](mcp.md).'} if release == OLDER else {}),
        }, 'Historic MIT notices')

    with patch('archives.catalog', return_value=[RELEASE, OLDER]) as catalog, \
         patch('archives.ensure_commits'), patch('archives.docs_snapshot', side_effect=snapshot):
        yield
        catalog.assert_called_once_with()


def verify_archive(test, out, older, latest):
    archived = out / 'docs' / older.tag
    search = json.loads((archived / 'search.json').read_text())
    test.assertEqual([row['url'] for row in search],
                     [url('index', older.tag), url('jwt', older.tag)])
    old_jwt = (archived / 'jwt/index.html').read_text()
    test.assertIn(f'<a href="/docs/{older.tag}/">MCP</a>', old_jwt)
    test.assertIn(f'/blob/{older.sha}/docs/content/docs/plugins/jwt.md', old_jwt)
    test.assertIn(f'data-search="/docs/{older.tag}/search.json"', old_jwt)
    test.assertIn(f'<a href="/docs/{latest.tag}/">{latest.tag}</a>', old_jwt)
    test.assertIn('<a href="/docs/jwt/">Latest docs</a>', old_jwt)
    test.assertFalse((archived / 'mcp/index.html').exists())
    test.assertNotIn('Better Auth client', old_jwt)
    test.assertIn('<small>Tokens and tools</small>', old_jwt)

    manifest = out/'versions.json'
    trusted = manifest.read_text()
    for key, value in [('tag', '../arbitrary'), ('search', '/../../outside.json'),
                       ('routes', ['/../../outside/'])]:
        tampered = json.loads(trusted)
        tampered[1][key] = value
        manifest.write_text(json.dumps(tampered))
        with test.assertRaisesRegex(ValueError, 'manifest does not match'):
            editions(out)
    manifest.write_text(trusted)

    index = archived/'jwt/index.html'
    original = index.read_text()
    index.unlink()
    try:
        index.symlink_to('../../index.html')
        with test.assertRaisesRegex(ValueError, 'Unexpected site symlink'):
            editions(out)
    finally:
        index.unlink()
        index.write_text(original)

def verify_current_install(test, out):
    for page in ('index.html', 'docs/setup/index.html'):
        html = (out / page).read_text()
        test.assertIn('<code>cargo add ferris-auth</code>', html)
        pin = f'<code>cargo add ferris-auth@={RELEASE.tag[1:]}</code>'
        test.assertIn(pin, html)
        test.assertLess(html.index('<code>cargo add ferris-auth</code>'), html.index(pin))
    home = (out / 'index.html').read_text()
    optional = home.split('class="terminal terminal-pin"', 1)[1].split('</div>', 1)[0]
    test.assertIn('Optional exact version', optional)
    test.assertIn(pin, optional)
    test.assertIn('class="copy"', optional)

    client = (out / 'docs/client/index.html').read_text()
    test.assertIn('<small>Concepts</small>', client)
    test.assertIn('aria-current="page">Better Auth client</a>', client)
    test.assertIn('createAuthClient', client)
    test.assertIn('<a href="/docs/mcp/">MCP</a>', client)
    test.assertIn(f'<a href="/docs/{RELEASE.tag}/">{RELEASE.tag}</a>', client)
    test.assertIn('<a href="/docs/client/">official Better Auth client</a>',
                  (out / 'docs/api/index.html').read_text())
