import json
from unittest import TestCase
from unittest.mock import patch
import gh_watch as runner
from gh_issues import Issues, API, LEGACY
from depwatch.versions import marker


class Migration(TestCase):
    def setUp(self):
        self.data = {LEGACY: [], API: []}
        self.posts = []
        self.enterContext(patch('gh_issues.send', self.send))
        self.client = Issues('fixture', True)

    def send(self, host, path, headers, payload=None):
        self.assertIn(host, self.data)
        self.assertEqual('Authorization' in headers, host == API)
        rows = self.data[host]
        if payload is None:
            self.assertIn('state=all', path)
            i = int(path.split('&page=')[1]) - 1
            return json.dumps(rows[i:i+1]), {}
        self.assertEqual(host, API)
        self.assertEqual(path, '/repos/ferris-auth/ferris-auth/issues')
        self.assertEqual(set(payload), {'title', 'body'})
        self.assertNotIn('@', str(payload))
        rows.append(dict(payload, number=len(rows)+1, state='closed'))
        self.posts.append(payload)
        return json.dumps(rows[-1]), {}

    def test_issue_histories(self):
        def item(n, v, **kw):
            return dict(number=n, title='edited', state='closed',
                        body=f'<!-- better-auth-upstream:v{v} -->', **kw)

        self.data[API] = [item(1, '1.8.0'), item(2, '1.9.0', pull_request={})]
        self.data[LEGACY] = [item(1, '1.7.33')]
        for write in (False, True, True):
            runner.upstream(Issues('fixture', write), '1.7.32', ['1.7.33', '1.8.0', '1.9.0'])
            self.assertEqual(len(self.posts), int(write))
        self.assertIn('v1.9.0', self.posts[0]['body'])

    def test_daily(self):
        w = runner.Watch()
        for key in ('older', 'new'):
            w.check(key, '1.0.0', 'stable', lambda: (['2.0.0'], 'https://example.org'), 'a')
        body = marker('older', '2.0.0')
        self.data[LEGACY] = [dict(number=1, title='', body=body)]
        runner.digest(self.client, w)
        runner.digest(self.client, w)
        self.assertEqual(len(self.posts), 1)
        self.assertNotIn(body, self.posts[0]['body'])

    def test_fail_closed(self):
        with patch('gh_issues.send', side_effect=TimeoutError), self.assertRaises(TimeoutError):
            runner.upstream(self.client, '1.7.32', ['1.7.33'])
        self.assertFalse(self.posts)

    def test_gate(self):
        env = dict(REVIEW='upstream', GITHUB_REPOSITORY=runner.REPO,
                   GITHUB_SERVER_URL='https://github.com', GITHUB_EVENT_NAME='schedule',
                   GITHUB_REPOSITORY_ID='1510247397', GITHUB_REPOSITORY_OWNER_ID='373191299',
                   GITHUB_REF=runner.MAIN)
        with self.assertRaises(ValueError):
            runner.target(env)
        env['WRITER'] = 'github'
        self.assertTrue(runner.target(env)[1])
        for field in [k for k in env if k.startswith('GITHUB')]:
            with self.assertRaises(ValueError):
                runner.target(env | {field: 'different'})
        env.update(WRITER='', GITHUB_EVENT_NAME='workflow_dispatch', MODE='dry-run')
        self.assertFalse(runner.target(env)[1])
        with self.assertRaises(ValueError):
            runner.target(env | {'MODE': 'create'})
