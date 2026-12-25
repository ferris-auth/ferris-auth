import json
import unittest
from unittest.mock import patch
from gh_public import PATH, listing, releases


def html(page, rows):
    route = dict(toc=[dict(anchorId="release-v"+t) for t, _ in rows],
                 page=page, repository=dict(id=803014189), selectedPage="releases")
    data = json.dumps(dict(payload=dict(releasesIndexRoute=route)))
    body = f'<script type="application/json">{data}</script>'
    for t, label in rows:
        body += (f'<section id="release-v{t}"><a href="{PATH}/tag/v{t}">v{t}</a>'
                 f'<span>{label}</span><relative-time></relative-time></section>')
    return body + f'<a href="{PATH}?page={page+1}">Next</a>'


class Anonymous(unittest.TestCase):
    @patch("gh_public.fetch")
    def test_stable_only(self, fetch):
        fetch.side_effect = [html(1, [("1.9.0", "Pre-release"), ("1.10.0", "Latest")]),
                             html(2, [("1.7.33", ""), ("1.7.32", "")])]
        self.assertEqual(listing("1.7.32"), ["1.7.33", "1.10.0"])

    @patch("gh_public.fetch")
    def test_incomplete(self, fetch):
        data = html(1, [("1.7.33", "")])
        for change in ("anchorId", "href=", "section id", "relative-time", "803014189"):
            fetch.return_value = data.replace(change, "x")
            with self.assertRaises((ValueError, KeyError, RuntimeError)):
                listing("1.7.32")

    @patch("gh_public.fetch")
    def test_403(self, fetch):
        from upstream_releases import candidates
        fetch.return_value = html(1, [("1.7.32", "")])
        with patch("upstream_releases.http.client.HTTPSConnection") as conn:
            conn.return_value.getresponse.return_value.status = 403
            self.assertEqual(candidates("1.7.32"), [])

    def test_metadata_requires_one_json_script(self):
        page = html(1, [("1.7.32", "")])
        unrelated = '<script data-comment="application/json">{"releasesIndexRoute":0}</script>'
        self.assertEqual(list(releases(unrelated + page, 1)), ["1.7.32"])
        end = page.index("</script>") + len("</script>")
        with self.assertRaises(ValueError):
            list(releases(page[:end] + page, 1))
        with self.assertRaises(ValueError):
            list(releases(page.replace('type="application/json"', 'type="text/plain"'), 1))
