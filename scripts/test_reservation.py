from unittest import TestCase
from unittest.mock import patch
import os
import subprocess
import tempfile
from pathlib import Path

import publish_patch as pub
from patch import PREFIX, git


class Reservation(TestCase):
    @patch('publish_patch.git')
    def test_live_refs(self, run):
        a, b = 'a'*40, 'b'*40
        head = a + '\trefs/heads/main\n' + ''.join(
            v+'\trefs/tags/'+k+'\n' for k,v in pub.ORIGINAL.items())
        prefix = b + '\trefs/tags/' + PREFIX
        for suffix in ['1\n'+a+'\trefs/tags/'+PREFIX+'3\n'+'c'*40+'\trefs/tags/'+PREFIX+'4', '3', '1^{}', '01', '0', '1\n'+prefix+'2']:
            run.return_value = head + prefix + suffix
            with self.assertRaises(ValueError):
                pub.remote()
        run.return_value = head + prefix + '2'
        self.assertEqual(pub.remote(), (a, {PREFIX+'2': b}))

    @patch.dict(os.environ, RETRY='')
    @patch('publish_patch.gate', return_value=(True, True))
    @patch('publish_patch.request', return_value={'full_name': pub.REPO, 'private': True,
            'id': 11, 'owner': {'id': 7, 'login': 'privatedevelopment'}})
    @patch('publish_patch.release')
    def test_lightweight_and_retry(self, release, request, gate):
        root = self.enterContext(tempfile.TemporaryDirectory())
        dest = Path(root)/'dest'
        src = Path(root)/'src'
        # Only local disposable repositories, using the already signed HEAD.
        commit = git('rev-parse', 'HEAD')
        subprocess.run(['git', 'init', '-q', '--bare', str(dest)], check=True)
        subprocess.run(['git', 'clone', '-q', '--no-local', '--bare', '.', str(src)], check=True)
        original = os.getcwd()
        self.addCleanup(os.chdir, original)
        os.chdir(src)
        git('remote', 'set-url', 'origin', str(dest))
        git('push', '--quiet', 'origin', commit + ':refs/heads/main')
        git('push', '--quiet', 'origin', 'refs/tags/v1.7.31', 'refs/tags/v1.7.31+rust.1')
        release.side_effect = [TimeoutError, None, None]
        with self.assertRaises(TimeoutError):
            pub.publish(commit)
        pub.publish(commit)
        pub.publish(commit)
        self.assertEqual(pub.remote(), (commit, {PREFIX+'2': commit}))
        self.assertEqual(git('--git-dir='+str(dest), 'cat-file', '-t', PREFIX+'2'), 'commit')
