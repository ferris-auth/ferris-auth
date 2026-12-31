"""Exercise the actual digest payload without contacting Gitea."""
from unittest import TestCase
from unittest.mock import Mock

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

    def test_check_caches_success_and_failed_fetches(self):
        watch = Watch()
        url = "https://crates.io/crates/example"
        ok = Mock(return_value=(["1.1.0"], url))
        failed = Mock(side_effect=RuntimeError)
        for location in ("Cargo.toml", "crates/member/Cargo.toml"):
            watch.check("cargo:example", "1.0.0", "stable", ok, location)
            watch.check("cargo:unavailable", "1.0.0", "stable", failed, location)
        ok.assert_called_once_with()
        failed.assert_called_once_with()
        update = marker("cargo:example", "1.1.0")
        self.assertEqual(set(watch.items), {update})
        self.assertEqual(watch.locations[update], {"Cargo.toml", "crates/member/Cargo.toml"})
        self.assertEqual(watch.duplicates, 1)
        self.assertEqual(watch.notes, {"cargo:unavailable skipped (RuntimeError)"})

    def test_public_github_and_tool_names_reach_lookup(self):
        watch = Watch()
        watch.check = Mock()
        watch.github("example/tool", "1.0.0")
        watch.tool("example", "1.0.0", "https://github.com/example/tool", list)
        self.assertEqual([c.args[0] for c in watch.check.call_args_list],
                         ["github:example/tool", "tool:example"])
        watch.github("internal/example", "1.0.0")
        watch.tool("internal", "1.0.0", "https://github.com/example/tool", list)
        self.assertEqual(watch.check.call_count, 2)
        self.assertEqual(watch.skips, {"excluded repository", "excluded tool"})
