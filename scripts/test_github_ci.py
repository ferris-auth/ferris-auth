import unittest
from pathlib import Path


class Checks(unittest.TestCase):
    def test_pull_requests_are_unprivileged(self):
        workflow = Path('.github/workflows/ci.yml').read_text()
        for required in ('  pull_request:', 'contents: read', 'persist-credentials: false',
                         'ubuntu-24.04', 'test/layout.py', 'bash scripts/github/test.sh'):
            self.assertIn(required, workflow)
        for unsafe in ('pull_request_target', 'secrets.', ': write', 'environment:',
                       'self-hosted', 'workflow_run', 'id-token', 'git push'):
            self.assertNotIn(unsafe, workflow)

    def test_clean_frozen_build(self):
        runner = Path('scripts/github/test.sh').read_text()
        self.assertLess(runner.index('cargo fetch --locked'), runner.index('--network=none'))
        self.assertIn('git archive HEAD', runner)
        self.assertEqual(runner.count('cargo test --frozen --workspace --all-targets'), 3)
        for name in ('sea-orm', 'postgres'):
            self.assertIn('--features ferris-auth/' + name, runner)
        self.assertNotIn('TOKEN', runner)
