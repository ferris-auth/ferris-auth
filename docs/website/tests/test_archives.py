"""Release verification and archive manifest checks."""
import hashlib
from pathlib import Path
import sys
from unittest import TestCase
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tools'))
import archives
import source
from markup import article


SHA = '1' * 40
TAG = 'v1.7.32-rust.9'


class ArchiveTests(TestCase):
    def test_catalog_numeric_order_and_history(self):
        releases = dict(archives.PUBLISHED, **{'v1.7.32-rust.11': SHA})
        with patch('archives.inventory', return_value=releases):
            catalog = archives.catalog()
            self.assertEqual([r.tag for r in catalog],
                             ['v1.7.32-rust.11', 'v1.7.32-rust.10', TAG, 'v1.7.32-rust.8'])
            self.assertTrue(catalog[-1].historical)
        with patch('archives.inventory', return_value={TAG: SHA}), self.assertRaisesRegex(
            ValueError, 'missing or moved'
        ):
            archives.catalog()

    def test_listing_filters_drafts_and_verifies_tag(self):
        repo = dict(id=1510247397, private=False, owner=dict(id=373191299), full_name=source.PROJECT)
        release = dict(tag_name=TAG, target_commitish=SHA, draft=False, published_at='now',
                       author=dict(login='ferris-release[bot]', type='Bot'))
        rows = [dict(release, draft=True), dict(release, author=dict(login='other', type='User')), release]
        with patch('source.api', side_effect=[repo, rows, {'object': {'type': 'commit', 'sha': SHA}}]):
            self.assertEqual(source.inventory(), {TAG: SHA})
        with patch('source.api', side_effect=[repo, rows, {'object': {'type': 'tag', 'sha': SHA}}]):
            with self.assertRaisesRegex(ValueError, 'Tag mismatch'):
                source.inventory()

    def test_only_listed_guides_and_hash_matching_bytes_are_read(self):
        files = {'LICENSE': b'mit', 'LICENSE-BETTER-AUTH.md': b'upstream mit',
                 source.path('index'): b'# Archived index\n\nApproved copy.'}
        manifest = {'LICENSE': 'LICENSE', 'LICENSE-BETTER-AUTH.md': 'LICENSE-BETTER-AUTH.md',
                    'pages/index.md': source.path('index')}
        files['docs/site/approved.txt'] = ''.join(
            hashlib.sha256(files[path]).hexdigest() + '  ' + key + '\n'
            for key, path in manifest.items()).encode()
        pages, _ = source.read_docs(files.__getitem__, partial=True)
        self.assertEqual(list(pages), ['index'])
        files[source.path('index')] = b'tampered'
        with self.assertRaisesRegex(ValueError, 'Unreviewed change'):
            source.read_docs(files.__getitem__, partial=True)

    def test_historical_install_uses_the_actual_distribution(self):
        setup = '# Setup\n\nThe port is not published on crates.io. Use a dedicated database.'
        _, current, _ = article('setup', setup, '1.7.32-rust.9', historic=True, published=True)
        self.assertIn('cargo add ferris-auth@=1.7.32-rust.9', current)
        self.assertNotIn('not published on crates.io', current)
        _, archive, _ = article('setup', setup, '1.7.32-rust.8', historic=True)
        self.assertIn('not published on crates.io', archive)
        self.assertNotIn('cargo add', archive)

    def test_client_guide_source_links_and_edition_routes(self):
        root = Path(__file__).resolve().parents[3]
        paths = (('api', '../../content/docs/concepts/client.md', 'client'),
                 ('client', '../plugins/mcp.md', 'mcp'))
        for slug, target, destination in paths:
            page = root / source.path(slug)
            self.assertIn(f']({target})', page.read_text())
            self.assertEqual((page.parent / target).resolve(strict=True), root / source.path(destination))
            route = lambda name: f'/docs/{TAG}/{name}/'
            _, _, html = article(slug, page.read_text(), TAG[1:], historic=True, route=route)
            self.assertIn(f'href="{route(destination)}"', html)
