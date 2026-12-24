from unittest import TestCase
from unittest.mock import Mock, patch
from gh_gate import ANCHOR, ORIGINAL, decide, eligible, policy, REPO, ANCHORS
from gh_smoke import verify

SHA = "a"*40
ENV = dict(GITHUB_REPOSITORY=REPO, GITHUB_REPOSITORY_ID="1510247397",
           GITHUB_REPOSITORY_OWNER_ID="373191299", GITHUB_SERVER_URL="https://github.com",
           GITHUB_REF="refs/heads/main", GITHUB_REF_PROTECTED="true", GITHUB_SHA=SHA,
           MODE="bootstrap", WRITER="bootstrap", CONFIRM=SHA,
           GITHUB_EVENT_NAME="workflow_dispatch")


class Protection(TestCase):
    def test_manual(self):
        self.assertEqual(policy(ENV, SHA, {}), "bootstrap")
        for key in ENV:
            with self.subTest(key=key), self.assertRaises(ValueError):
                policy(ENV | {key: "wrong"}, SHA, {})
        for mode in ("dry-run", "smoke"):
            self.assertEqual(policy(ENV | dict(MODE=mode, WRITER=""), SHA, {}), mode)

    def test_push(self):
        env = ENV | dict(WRITER="github", MODE="", GITHUB_EVENT_NAME="push")
        event = dict(ref=ENV["GITHUB_REF"], after=SHA, forced=False, deleted=False)
        self.assertEqual(policy(env, SHA, event), "auto")
        for key in event:
            with self.assertRaises(ValueError):
                policy(env, SHA, event | {key: True})

    def test_history(self):
        tags = {**ANCHORS, ANCHOR: ORIGINAL}
        first = "v1.7.32-rust.9"
        self.assertEqual(decide(tags, SHA, "bootstrap", None), first)
        self.assertIsNone(decide(tags, SHA, "auto", None))
        with self.assertRaises(ValueError):
            decide(tags | {ANCHOR: SHA}, SHA, "bootstrap", None)
        tags[first] = "b"*40
        for paths, expected in [("docs/x", None), ("packages/x.rs", "v1.7.32-rust.10")]:
            self.assertEqual(decide(tags, SHA, "auto", Mock(return_value=paths)), expected)
        with self.assertRaises(ValueError):
            decide(tags, SHA, "bootstrap", None)

    @patch("gh_gate.time.sleep")
    def test_success_only(self, sleep):
        main = dict(sha=SHA, commit=dict(verification=dict(verified=True)))
        run = dict(path=".github/workflows/ci.yml", event="push", head_branch="main",
                   head_sha=SHA, head_repository=dict(id=1510247397), conclusion="success")
        for key in run:
            bad = {key: dict(id=99) if key == "head_repository" else "wrong"}
            with self.assertRaises(ValueError):
                eligible(Mock(side_effect=[main, dict(workflow_runs=[run | bad])]), SHA)
        eligible(Mock(side_effect=[main, dict(workflow_runs=[run | dict(conclusion=None)]),
                                   dict(workflow_runs=[run])]), SHA, wait=True)
        sleep.assert_called_once()
        with self.assertRaises(ValueError):
            eligible(Mock(return_value=main | dict(sha="old")), SHA)

    def test_smoke(self):
        env = ENV | dict(MODE="smoke", APP_SLUG="ferris-release")
        repo = dict(id=1510247397, owner=dict(id=373191299), full_name=REPO)
        data = dict(total_count=1, repositories=[repo])
        get = Mock(side_effect=[data, dict(object=dict(type="commit", sha=SHA))])
        verify(env, get)
        self.assertEqual([c.args for c in get.call_args_list],
                         [("/installation/repositories?per_page=2",), ("/git/ref/heads/main",)])
        with self.assertRaises(ValueError):
            verify(env, Mock(return_value=data | dict(total_count=2)))
        with self.assertRaises(ValueError):
            verify(env | dict(APP_SLUG="other"), None)
