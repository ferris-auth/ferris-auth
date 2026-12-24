from hashlib import sha256
import json
from unittest import TestCase
from unittest.mock import patch

import crate_registry as reg
from crate_stage import NAMES
from patch import BASE, plan
from release_policy import ANCHORS
import release_api

V = plan(ANCHORS, 'a')[1:]


class Registry(TestCase):
    def setUp(self):
        self.enterContext(patch.object(reg, 'PUBLIC_READS', False))
        self.files = {n: (dict(vers=V, cksum=sha256(n.encode()).hexdigest()), n.encode())
                      for n in NAMES}
        self.rows = {}
        self.writes = []
        self.fail = None
        self.block = None
        self.enterContext(patch.object(reg, 'request', self.request))

    def request(self, path, key=None, payload=None):
        if not key:
            if self.block and self.block in path:
                raise RuntimeError('public')
            return
        if path == '/config.json':
            return json.dumps({'api': reg.API, 'dl': reg.API+reg.DL, 'auth-required': True})
        if payload:
            name = payload.decode()
            if name == self.fail:
                raise TimeoutError
            self.writes.append(name)
            self.rows[name] = json.dumps(self.files[name][0])
            return b'{"ok":true}'
        if path.endswith('/download'):
            return path.split('/')[-3].encode()
        return self.rows.get(path.split('/')[-1], '')

    def test_partial_retry(self):
        self.fail = NAMES[3]
        with self.assertRaises(TimeoutError):
            reg.upload('fixture', V, self.files)
        self.assertEqual(self.writes, list(NAMES[:3]))
        self.fail = None
        first = reg.upload('fixture', V, self.files)
        self.assertEqual(reg.upload('fixture', V, self.files), first)
        self.assertEqual(self.writes, list(NAMES))
        self.assertEqual(len(first.splitlines()), 7)
        with patch('release_api.request') as api:
            api.side_effect = [None, None, None]
            with self.assertRaises(ValueError):
                release_api.release('v'+V, 'a'*40, BASE, checksums=first)
            data = api.call_args_list[1].args[1]
            api.side_effect = None
            api.return_value = data
            release_api.release('v'+V, 'a'*40, BASE, create=False)

    def test_fail_before_first_write(self):
        self.block = '/download'
        with self.assertRaises(RuntimeError):
            reg.upload('fixture', V, self.files)
        self.block = None
        self.rows[NAMES[-1]] = json.dumps(dict(vers=V, yanked=True))
        with self.assertRaises(ValueError):
            reg.upload('fixture', V, self.files)
        self.assertFalse(self.writes)

    def test_bad_download(self):
        self.files[NAMES[0]][0]['cksum'] = '0'*64
        with self.assertRaisesRegex(ValueError, 'checksum'):
            reg.upload('fixture', V, self.files)
        self.assertEqual(self.writes, [NAMES[0]])

    def test_existing_archive_conflict_before_writes(self):
        name = NAMES[-1]
        self.files[name][0]['cksum'] = '0'*64
        self.rows[name] = json.dumps(self.files[name][0])
        with self.assertRaisesRegex(ValueError, 'existing archive'):
            reg.upload('fixture', V, self.files)
        self.assertFalse(self.writes)
