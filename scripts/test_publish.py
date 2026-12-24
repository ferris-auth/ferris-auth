import os
from unittest import TestCase
from unittest.mock import patch, call

import publish_patch as pub
from patch import BASE, PREFIX

A, B, C = ['a'*40, 'b'*40, 'c'*40]
ONE, TWO = PREFIX+'8', PREFIX+'9'


class Publish(TestCase):
    def setUp(self):
        self.enterContext(patch.object(pub.registry, 'PUBLIC_READS', False))
        self.enterContext(patch.dict(os.environ, RETRY=''))
        for key in ('request', 'gate', 'remote', 'release', 'git'):
            setattr(self, key, self.enterContext(patch.object(pub, key)))
        self.request.return_value = {'full_name': pub.REPO, 'private': True,
            'id': 11, 'owner': {'id': 7, 'login': 'privatedevelopment'}}
        self.gate.return_value = (True, True)
        self.git.return_value = 'Cargo.lock'
        def refs(*args):
            tip, tags = self.remote()
            return tip, {PREFIX+'2': 'd'*40, ONE: A, **tags}
        self.enterContext(patch.object(pub, 'remote', refs))

    def test_docs_advance(self):
        before, after = (C, {ONE: A}), (C, {ONE: A, TWO: B})
        self.remote.side_effect = [before, before, after, after]
        self.git.side_effect = ['', C, '', 'docs/patch.md', '', 'packages/p/lib.rs', '']
        pub.publish(B)
        self.git.assert_any_call('push', '--no-follow-tags', 'origin', B+':refs/tags/'+TWO)
        self.release.assert_has_calls([call(ONE, A, BASE, create=False), call(TWO, B, BASE)])

    def test_superseded_code(self):
        self.remote.return_value = (C, {})
        self.git.side_effect = ['', C, '', 'packages/p/lib.rs']
        with self.assertRaisesRegex(ValueError, 'newer code'):
            pub.publish(B)
        self.release.assert_not_called()

    def test_collision(self):
        self.remote.side_effect = [(B, {}), (B, {TWO: C})]
        with self.assertRaisesRegex(ValueError, 'refs changed'):
            pub.publish(B)
        self.release.assert_called_once_with(ONE, A, BASE, create=False)

    def test_interrupted(self):
        self.remote.return_value = (B, {ONE: B})
        self.release.side_effect = [TimeoutError, None, None]
        with self.assertRaises(TimeoutError):
            pub.publish(B)
        pub.publish(B)
        pub.publish(B)
        self.git.assert_not_called()
        self.release.assert_called_with(ONE, B, BASE)

    def test_old_reservation(self):
        self.remote.return_value = (C, {ONE: A})
        os.environ['RETRY'] = B
        with self.assertRaises(ValueError):
            pub.publish(C)
        os.environ['RETRY'] = A
        pub.publish(C)
        self.release.assert_called_once_with(ONE, A, BASE)

    def test_incomplete_previous(self):
        self.remote.return_value = (B, {ONE: A})
        self.release.side_effect = ValueError('missing')
        with self.assertRaises(ValueError):
            pub.publish(B)
        self.git.assert_called_once_with('merge-base', '--is-ancestor', A, B)

    def test_private_only(self):
        self.request.return_value['private'] = False
        with self.assertRaises(ValueError):
            pub.publish(B)
        self.remote.assert_not_called()

    def test_changed_tag(self):
        self.remote.side_effect = [(B, {}), (B, {}), (B, {TWO: C})]
        with self.assertRaises(ValueError):
            pub.publish(B)
        self.release.assert_called_once_with(ONE, A, BASE, create=False)

    def test_late_docs_followup(self):
        after = (C, {TWO: B})
        self.remote.side_effect = [(B, {}), (C, {}), after, after]
        self.git.side_effect = ['', 'Cargo.lock', '', C, '', 'packages/p/README.md', '']
        pub.publish(B)
        self.release.assert_called_with(TWO, B, BASE)

    def test_no_duplicate_for_unchanged_code(self):
        self.remote.return_value = (B, {ONE: A})
        self.git.return_value = 'docs/README.md'
        pub.publish(B)
        self.release.assert_called_once_with(ONE, A, BASE, create=False)
