"""Exercise public reads against a fake transport, without network or credentials."""
from hashlib import sha256
import json
from unittest import TestCase
from unittest.mock import patch

import crate_registry as reg
from crate_stage import NAMES
from patch import BASE, plan
from release_policy import ANCHORS
import publish_patch as pub


class Public(TestCase):
    def setUp(self):
        self.enterContext(patch.object(reg, 'PUBLIC_READS', True))
        self.mock = self.enterContext(patch('crate_registry.http.client.HTTPSConnection'))
        self.conn = self.mock.return_value
        self.conn.request.side_effect = self.serve
        self.version = plan(ANCHORS, 'a')[1:]
        self.data = {n: (dict(vers=self.version, cksum=sha256(n.encode()).hexdigest()),
                         n.encode()) for n in NAMES}
        self.sent = []
        self.bad = False

    def serve(self, method, path, payload, headers):
        auth = headers.get('Authorization')
        res = self.conn.getresponse.return_value
        res.status = 200
        if method == 'PUT':
            self.assertEqual(auth, 'Bearer fixture')
            self.sent.append(payload.decode())
            value = b'{"ok":true}'
        elif path.endswith('config.json'):
            value = json.dumps({'api': reg.API, 'dl': reg.API+reg.DL, 'auth-required': False})
        elif path.endswith('/download'):
            value = b'corrupt' if not auth and self.bad else path.split('/')[-3].encode()
        else:
            name = path.split('/')[-1]
            if name not in self.sent:
                res.status = 404
            value = json.dumps(self.data[name][0])
        res.read.return_value = value

    def test_anonymous_and_authenticated(self):
        reg.upload('fixture', self.version, self.data)
        self.assertEqual(self.sent, list(NAMES))
        self.bad = True
        with self.assertRaisesRegex(ValueError, 'anonymous read'):
            reg.upload('fixture', self.version, self.data)
        self.assertEqual(self.sent, list(NAMES))

    def test_anonymous_write_and_unplanned_public(self):
        with self.assertRaises(ValueError):
            reg.request('/api/v1/crates/new', None, b'file')
        self.conn.request.assert_not_called()
        with patch.object(reg, 'PUBLIC_READS', False), self.assertRaises(RuntimeError):
            reg.preflight('fixture')

    @patch('publish_patch.gate', return_value=(True, True))
    @patch('publish_patch.request')
    @patch('publish_patch.remote', side_effect=StopIteration)
    def test_pinned_owner(self, remote, request, gate):
        request.return_value = dict(id=11, private=False, full_name=pub.REPO,
                                    owner=dict(id=7, login='privatedevelopment'))
        with self.assertRaises(StopIteration):
            pub.publish('a'*40)
        request.return_value['owner']['id'] = 8
        with self.assertRaises(ValueError):
            pub.publish('a'*40)
        remote.assert_called_once()
