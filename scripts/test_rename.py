from unittest import TestCase
from unittest.mock import patch

import release_api
from crate_stage import NAMES, OLD_NAMES, FIRST_FERRIS
from release_policy import ANCHORS, allowed


class Rename(TestCase):
    def test_historical_versions(self):
        for tag in ANCHORS:
            with self.assertRaises(ValueError):
                allowed(tag[1:])
        self.assertEqual(len(set(NAMES)), 7)
        self.assertTrue(set(NAMES).isdisjoint(OLD_NAMES))

    @patch("release_api.request")
    def test_archive_names(self, request):
        for revision, expected in ((7, OLD_NAMES), (8, FIRST_FERRIS), (9, NAMES)):
            tag = f"v1.7.32-rust.{revision}"
            sha = ANCHORS.get(tag, "a"*40)
            header = (f"Upstream base 1.7.32\n\nRust revision {sha}\n\n"
                      "Partial port. See docs/README.md at this revision for limitations."
                      "\n\nSHA256\n\n```\n")
            for names in (NAMES, OLD_NAMES, FIRST_FERRIS):
                lines = [f"{'0'*64}  {n}-{tag[1:]}.crate" for n in names]
                request.return_value = dict(name=tag, tag_name=tag, target_commitish=sha,
                    draft=False, prerelease=True, body=header+"\n".join(lines)+"\n```")
                if names == expected:
                    release_api.release(tag, sha, "1.7.32", create=False)
                else:
                    with self.assertRaises(ValueError):
                        release_api.release(tag, sha, "1.7.32", create=False)

    def test_consumer_and_index(self):
        from crate_stage import INDEX
        from patch_gate import REPO
        self.assertEqual(REPO, 'privatedevelopment/ferris-auth')
        self.assertEqual(NAMES[-1], 'ferris-auth')
        self.assertEqual(OLD_NAMES[-1], 'better-auth')
        self.assertTrue(INDEX.endswith('/api/packages/privatedevelopment/cargo/'))
        self.assertTrue(all(n.startswith('ferris-auth') for n in NAMES))

    def test_staging_order(self):
        self.assertCountEqual(NAMES, FIRST_FERRIS)
        self.assertEqual(NAMES[1:4], ('ferris-auth-api-key',
            'ferris-auth-sea-orm-adapter', 'ferris-auth-oauth-provider'))
        self.assertLess(NAMES.index('ferris-auth-oauth-provider'),
                        NAMES.index('ferris-auth-mcp'))
