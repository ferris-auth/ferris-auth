"""Exercise the actual digest payload without contacting Gitea."""
from unittest import TestCase

from depwatch.collect import Watch
from depwatch.issues import publish
from depwatch.versions import marker


class DependencyIssues(TestCase):
    def test_unassigned_without_mentions(self):
        watch = Watch()
        key = "npm:@scope/tool"
        link = "https://www.npmjs.com/package/@scope/tool"
        watch.check(key, "1.0.0", "stable", lambda: (["1.1.0"], link), "package.json")
        expected = marker(key, "1.1.0")
        issues = []

        def request(page=0, payload=None):
            if payload is None:
                return issues, {"x-total-count": str(len(issues))}
            self.assertEqual(set(payload), {"title", "body"})
            self.assertNotIn("@", payload["title"] + payload["body"].replace(link, ""))
            self.assertIn(link, payload["body"])
            self.assertIn(expected, payload["body"])
            issues.append(dict(payload, number=1, state="open"))
            return issues[0], {}

        self.assertEqual(publish(watch, request), 1)
        self.assertEqual(publish(watch, request), 0)
        issues[0].update(state="closed", body="Previous wording\n" + expected)
        self.assertEqual(publish(watch, request), 0)
        self.assertEqual(len(issues), 1)
