import unittest
from unittest.mock import patch
import release_api
from patch import plan, PREFIX


class PatchTests(unittest.TestCase):
    def test_order(self):
        tags = {PREFIX+"10": "a", PREFIX+"9": "b", "v1.7.31": "c"}
        self.assertEqual(plan(tags, "d"), PREFIX+"11")
        self.assertEqual(plan(tags, "a"), PREFIX+"10")
        self.assertEqual(plan({}, "a"), PREFIX+"1")

    def test_conflicts(self):
        for tags in [{PREFIX+"0": "a"}, {PREFIX+"1": "a", PREFIX+"2": "a"}]:
            with self.assertRaises(ValueError):
                plan(tags, "a")

    @patch("builtins.print")
    @patch("release_api.request")
    def test_retry(self, request, output):
        store = {}
        def mock(path, body=None):
            if body:
                store.update(body)
            return store or None
        request.side_effect = mock
        for _ in range(2):
            release_api.release(PREFIX+"1", "a"*40, "1.7.31")
        self.assertTrue(store["prerelease"])
        self.assertEqual(sum(len(c.args)==2 for c in request.call_args_list), 1)
        with self.assertRaises(ValueError):
            release_api.release(PREFIX+"1", "b"*40, "1.7.31")


    @patch("patch.git")
    def test_stale(self, git):
        from patch import publish
        import os
        with patch.dict(os.environ, dict(GITHUB_EVENT_NAME="workflow_dispatch",
                        GITHUB_REF="refs/heads/main", GITHUB_SHA="a", CONFIRM="a")):
            git.side_effect = ["", "b refs/heads/main"]
            with self.assertRaises(ValueError):
                publish("a")
            self.assertEqual(git.call_count, 2)
            os.environ["GITHUB_REF"] = "refs/heads/live"
            with self.assertRaises(ValueError):
                publish("a")

if __name__ == "__main__":
    unittest.main()
