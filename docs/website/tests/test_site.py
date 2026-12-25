"""Exercise the production site generator and validator without network."""
from contextlib import chdir, redirect_stdout
from hashlib import sha256
from io import StringIO
import json
from pathlib import Path
import runpy
import shutil
import sys
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch

WEBSITE = Path(__file__).resolve().parents[1]
REPO = WEBSITE.parents[1]
sys.path.insert(0, str(WEBSITE / 'tools'))

import build
import source
from archive_checks import RELEASE, OLDER, archive_fixture, verify_archive

REVISION = '2' * 40


class SiteTest(TestCase):
    def test_build_and_check_real_site(self):
        with TemporaryDirectory() as temp, redirect_stdout(StringIO()) as output:
            root = Path(temp)
            website = root / 'docs/website'
            website.mkdir(parents=True)
            for subdir in ('templates', 'brand', 'static'):
                shutil.copytree(WEBSITE / subdir, website / subdir)
            approved = ['LICENSE', 'LICENSE-BETTER-AUTH.md', 'docs/site/approved.txt']
            approved.extend(source.path(slug) for slug in source.SLUGS)
            for path in approved:
                target = root / path
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(REPO / path, target)
            with chdir(website):
                self.build_site()
                self.check_site(root)
        self.assertIn('Rendered 14 guides', output.getvalue())
        self.assertIn('asset paths, markup and content guards passed', output.getvalue())

    def build_site(self):
        (Path('static') / 'unsafe.js').symlink_to('theme.js')
        with patch('subprocess.check_output', return_value=REVISION + '\n') as git:
            with self.assertRaisesRegex(ValueError, 'Unexpected asset symlink'):
                build.render(RELEASE, {}, '', [])
            (Path('static') / 'unsafe.js').unlink()
            with archive_fixture():
                runpy.run_path(str(WEBSITE / 'tools/build.py'), run_name='__main__')
            git.assert_called_with(['git', 'rev-parse', 'HEAD'], text=True)

    def check_site(self, root):
        out = Path('dist')
        check = str(WEBSITE / 'tools/check.py')
        runpy.run_path(check, run_name='__main__')
        meta = json.loads((out / 'release.json').read_text())
        self.assertEqual(meta, dict(
            tag=RELEASE.tag, sha=RELEASE.sha, main=REVISION,
            archives={RELEASE.tag: RELEASE.sha, OLDER.tag: OLDER.sha}))
        for page in ('index.html', 'docs/setup/index.html'):
            html = (out / page).read_text()
            self.assertIn('<code>cargo add ferris-auth</code>', html)
            self.assertNotIn('cargo add ferris-auth@=', html)
        routes = json.loads((out / 'search.json').read_text())
        self.assertEqual([r['url'] for r in routes], [build.url(slug) for slug in source.SLUGS])
        verify_archive(self, out, OLDER, RELEASE)
        bundle, = (out / 'assets/wheel').glob('wheel.*.js')
        self.assertEqual(bundle.name, 'wheel.' + sha256(bundle.read_bytes()).hexdigest()[:16] + '.js')
        self.assertIn((Path('brand') / 'turn.js').read_bytes(), bundle.read_bytes())

        original = bundle.read_bytes()
        self.assertTrue(original.endswith(b'attachWheel(wheelMotion(), wheelColors);'))
        bundle.write_bytes(original + b'\n// edited\n')
        with self.assertRaises(AssertionError):
            runpy.run_path(check, run_name='__main__')
        bundle.write_bytes(original)

        home = out / 'index.html'
        html = home.read_text()
        for invalid in ('//elsewhere.test/fail', '/../outside.html', '/404.html'):
            with self.subTest(invalid=invalid):
                (root / 'docs/website/outside.html').write_text('local file')
                home.write_text(html.replace('</body>', f'<img src="{invalid}"></body>'))
                with self.assertRaises(AssertionError):
                    runpy.run_path(check, run_name='__main__')
