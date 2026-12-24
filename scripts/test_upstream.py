from unittest import TestCase
from unittest.mock import patch

import upstream_issues as issues
import upstream_releases as releases


def item(tag, **flags):
    return dict(dict(id=tag, tag_name=tag, draft=False, prerelease=False,
                     published_at='date', html_url=releases.URL + tag[1:]), **flags)


class Upstream(TestCase):
    @patch('upstream_releases.page')
    def test_stable(self, page):
        page.side_effect = [
            ([item('v1.10.0'), item('v1.8.1', draft=True), item('v1.8.2', prerelease=True),
              item('v1.8.3-beta.1'), item('plugin@3.1.2')], True),
            ([item('v1.7.31'), item('v1.7.32'), item('v1.6.88'), item('v1.10.0'), item('v01.7.33')], True)]
        self.assertEqual(releases.candidates('1.7.31'), ['1.7.32', '1.10.0'])

    @patch('upstream_releases.page')
    def test_limit(self, page):
        page.side_effect = lambda n: ([item(f'v1.0.{n}')], True)
        self.assertEqual(releases.candidates('1.0.10'), [])
        self.assertEqual(page.call_count, 10)
        page.reset_mock()
        self.assertEqual(releases.candidates('1.0.1'), [])
        self.assertEqual(page.call_count, 1)
        with self.assertRaises(RuntimeError):
            releases.candidates('0.0.1')
        page.side_effect = [([item('v2.0.0')], True), TimeoutError]
        with self.assertRaises(TimeoutError):
            releases.candidates('1.7.31')

    @patch('upstream_issues.baseline', return_value='1.7.31')
    @patch('upstream_issues.request')
    def test_catch_up(self, api, base):
        def row(i, v, **kwargs):
            return dict(id=i, title='edited', body=f'<!-- better-auth-upstream:v{v} -->', **kwargs)
        rows = [row(1, '1.7.32', state='open'), row(2, '1.8.0', state='closed'),
                row(3, '1.9.0', pull_request={})]
        rows += [dict(id=41, title='empty'), dict(id=42, title='null', body=None)]
        posts = []
        def mock(query='', body=None):
            if not body:
                self.assertIn('state=all&type=issues', query)
                n = int(query.split('page=')[1])
                return rows[n-1:n]
            posts.append(body)
            result = dict(body, number=len(rows)+1, id=len(rows)+1)
            rows.append(result)
            return result
        api.side_effect = mock
        versions = ['1.7.32', '1.8.0', '1.9.0', '1.10.1', '1.10.1']
        issues.track(versions, True)
        self.assertFalse(posts)
        issues.track(versions, False)
        issues.track(versions, False)
        self.assertEqual(len(posts), 2)
        for payload in posts:
            self.assertEqual(set(payload), {'title', 'body'})
            self.assertNotIn('@', payload['title'] + payload['body'])
        self.assertIn(releases.URL+'1.9.0', posts[0]['body'])
        api.side_effect = [[], TimeoutError]
        with self.assertRaises(TimeoutError):
            issues.track(['2.0.0'], False)

    def test_modes(self):
        env = dict(GITHUB_SERVER_URL=issues.SERVER, GITHUB_REPOSITORY=issues.REPO,
                   GITHUB_REF=issues.MAIN, GITHUB_EVENT_NAME='schedule')
        self.assertFalse(issues.mode(env))
        env.update(GITHUB_EVENT_NAME='workflow_dispatch', MODE='dry-run')
        self.assertTrue(issues.mode(env))
        for change in [dict(GITHUB_REF='refs/heads/x'), dict(MODE='2.0.0'),
                       dict(GITHUB_EVENT_NAME='pull_request')]:
            with self.assertRaises(ValueError):
                issues.mode(env | change)
