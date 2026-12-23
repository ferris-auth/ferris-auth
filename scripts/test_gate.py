import json
import os
from pathlib import Path
import tempfile
from unittest import TestCase
from unittest.mock import Mock, patch

from patch_gate import gate, MAIN, REPO, SERVER

SHA = 'b'*40


class Gate(TestCase):
    def setUp(self):
        self.enterContext(patch.dict(os.environ, dict(
            GITHUB_SERVER_URL=SERVER, GITHUB_REPOSITORY=REPO, GITHUB_REF=MAIN,
            GITHUB_EVENT_NAME='workflow_dispatch', GITHUB_SHA=SHA, CONFIRM='dry-run', RETRY='')))
        self.git = Mock()

    def test_manual(self):
        self.assertEqual(gate(SHA, self.git), (True, False))
        os.environ['CONFIRM'] = SHA
        self.assertEqual(gate(SHA, self.git), (True, True))
        for key, value in [('GITHUB_REF', 'refs/tags/v1.7.31+rust.1'),
                           ('GITHUB_REF', 'refs/heads/topic'),
                           ('GITHUB_EVENT_NAME', 'pull_request'),
                           ('GITHUB_EVENT_NAME', 'pull_request_target'), ('GITHUB_SHA', 'a'*40),
                           ('GITHUB_REPOSITORY', 'fork/project'), ('GITHUB_EVENT_NAME', 'release'),
                           ('CONFIRM', 'abcd'), ('RETRY', 'main')]:
            with patch.dict(os.environ, {key: value}), self.assertRaises(ValueError):
                gate(SHA, self.git)

    def test_range(self):
        path = Path(self.enterContext(tempfile.TemporaryDirectory())) / 'event.json'
        os.environ.update(GITHUB_EVENT_NAME='push', GITHUB_EVENT_PATH=str(path), CONFIRM='')
        path.write_text(json.dumps(dict(before='a'*40, after=SHA, ref=MAIN)))
        for changed in ['packages/x/src/lib.rs', 'Cargo.toml', 'Cargo.lock',
                        'packages/db/v1.sql', 'packages/x/fixtures.jsonl']:
            self.git.return_value = 'docs/guide.md\0' + changed
            self.assertEqual(gate(SHA, self.git), (True, True))
        self.git.return_value = 'docs/patch.md\0packages/x/README.md'
        self.assertEqual(gate(SHA, self.git), (False, False))
        path.write_text(json.dumps(dict(before='0'*40, after=SHA, ref=MAIN)))
        with self.assertRaises(ValueError):
            gate(SHA, self.git)
