from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase
from unittest.mock import patch
import os
from gh_api import reserve, release, previous
import gh_release as job
from test_gh_policy import ENV, SHA

TAG = "v1.7.32-rust.9"


class Publication(TestCase):
    def test_immutable(self):
        repo = {}
        calls = []

        def call(url, body=None):
            if body is not None:
                calls.append(url)
                if url == "/git/refs":
                    repo["/git/ref/tags/" + TAG] = dict(
                        ref=body["ref"], object=dict(type="commit", sha=body["sha"]))
                elif url == "/releases":
                    repo["/releases/tags/" + TAG] = body | dict(
                        author=dict(login="ferris-release[bot]"))
                else:
                    self.fail()
            return repo.get(url)

        for _ in range(2):
            reserve(call, TAG, SHA)
            release(call, TAG, SHA, "Rust revision " + SHA + "\n")
            previous(call, TAG, SHA)
        with self.assertRaises(ValueError):
            reserve(call, TAG, "b"*40)
        with self.assertRaises(ValueError):
            release(call, TAG, SHA, "changed")
        self.assertEqual(calls, ["/git/refs", "/releases"])

    def test_phases(self):
        root = Path(self.enterContext(TemporaryDirectory()))
        event = root/"event"
        event.write_text("{}")
        env = ENV | dict(GITHUB_EVENT_PATH=str(event), GITHUB_OUTPUT=str(root/"out"))
        self.enterContext(patch.dict(os.environ, env, clear=True))

        def mock(name, result=None):
            return self.enterContext(patch.object(job, name, return_value=result))

        mock("check", SHA)
        mock("local", (TAG, job.ANCHOR, "prev"))
        mock("git", "prev")
        mock("build")
        mock("resolve")
        mock("bundle", {})
        mock("eligible")
        mock("request")
        upload, tag, done = mock("sync"), mock("reserve"), mock("release")
        job.main("plan")
        os.environ.update(APPROVED=(root/"out").read_text().strip().split("=")[1])
        with self.assertRaises(ValueError):
            job.main("upload")
        upload.assert_not_called()
        os.environ.update(PUBLISH_TOKEN="fixture")
        job.main("upload")
        self.assertTrue(upload.call_args.kwargs["bootstrap"])
        tag.assert_not_called()
        os.environ.update(RELEASE_TOKEN="fixture", APP_SLUG="ferris-release")
        job.main("finish")
        self.assertEqual(len(upload.call_args.args), 2)
        tag.assert_called_once()
        done.assert_called_once()

    def test_workflow(self):
        text = Path(".github/workflows/release.yml").read_text()
        smoke, write = text.split("\n  release:")
        for x in ("secrets.", "crates-io-auth-action", "permission-contents: write",
                  "pull_request", "workflow_run"):
            self.assertNotIn(x, smoke)
        self.assertIn("permission-contents: read", smoke)
        self.assertEqual(write.count("secrets."), 1)
        self.assertIn("secrets.CARGO_BOOTSTRAP_TOKEN", write)
        self.assertLess(write.index("gh_release.py upload"), write.index("id: app"))
        self.assertNotIn("private-key:", text)
        self.assertNotIn("contents: write\n", text.replace("permission-contents:", "-"))
