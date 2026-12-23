from unittest import TestCase
from unittest.mock import patch
import os
import subprocess
import tempfile
from pathlib import Path

import publish_patch as pub
from patch import BASE, PREFIX, git
from release_sequence import LEGACY
from release_policy import ANCHORS, WITHDRAWN, BASELINE


class Reservation(TestCase):
    @patch('publish_patch.git')
    def test_live_refs(self, run):
        a = 'a'*40
        head = a + '\trefs/heads/main\n'
        refs = pub.ORIGINAL | ANCHORS
        def snapshot(tags):
            run.return_value = head + ''.join(
                v+'\trefs/tags/'+k+'\n' for k,v in tags.items())
            return pub.remote()
        self.assertEqual(snapshot(refs), (a, ANCHORS))
        for suffix in ['0', '04', '1', '5', '4^{}', '2', '3']:
            with self.assertRaises(ValueError):
                snapshot(refs | {'v1.7.31-rust.'+suffix: a})
        for tag in refs:
            with self.assertRaises(ValueError):
                snapshot({k:v for k,v in refs.items() if k != tag})
        with self.assertRaises(ValueError):
            snapshot(refs | {PREFIX+'4': ANCHORS[BASELINE]})

    @patch.dict(os.environ, RETRY='')
    @patch('publish_patch.gate', return_value=(True, True))
    @patch('publish_patch.request', return_value={'full_name': pub.REPO, 'private': False,
            'id': 11, 'owner': {'id': 7, 'login': 'privatedevelopment'}})
    @patch('publish_patch.release')
    def test_lightweight_and_retry(self, release, request, gate):
        root = self.enterContext(tempfile.TemporaryDirectory())
        dest = Path(root)/'dest'
        src = Path(root)/'src'
        commit = git('rev-parse', 'HEAD')
        subprocess.run(['git', 'init', '-q', '--bare', str(dest)], check=True)
        subprocess.run(['git', 'clone', '-q', '--no-local', '--bare', '.', str(src)], check=True)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(src)
        git('remote', 'set-url', 'origin', str(dest))
        git('push', '--quiet', 'origin', commit + ':refs/heads/main',
            'refs/tags/v1.7.31', 'refs/tags/v1.7.31+rust.1',
            'refs/tags/'+WITHDRAWN, 'refs/tags/'+BASELINE)
        if BASE == LEGACY:
            os.environ['RETRY'] = ANCHORS[WITHDRAWN]
            with self.assertRaisesRegex(ValueError, 'withdrawn'):
                pub.publish(commit)
            release.assert_not_called()
            os.environ['RETRY'] = ANCHORS[BASELINE]
            pub.publish(commit)
            release.assert_called_once_with(BASELINE, ANCHORS[BASELINE], pub.BASE)
        else:
            os.environ['RETRY'] = ANCHORS[BASELINE]
            with self.assertRaisesRegex(ValueError, 'cannot promote'):
                pub.publish(commit)
            release.assert_not_called()
        os.environ['RETRY'] = ''
        release.side_effect = [None, TimeoutError, None, None]
        with patch('publish_patch.changes', return_value=True), self.assertRaises(TimeoutError):
            pub.publish(commit)
        pub.publish(commit)
        pub.publish(commit)
        tag = PREFIX + ('4' if BASE == LEGACY else '1')
        self.assertEqual(pub.remote(), (commit, ANCHORS | {tag: commit}))
        self.assertEqual(git('--git-dir='+str(dest), 'cat-file', '-t', tag), 'commit')
