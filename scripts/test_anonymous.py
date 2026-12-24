from hashlib import sha256
import json
from unittest import TestCase
from unittest.mock import patch

import registry_check as c


class Anonymous(TestCase):
    @patch('registry_check.PUBLIC_READS', True)
    @patch('registry_check.checksums')
    @patch('registry_check.entry')
    @patch('registry_check.request')
    def test_public_manifest(self, get, index, sums):
        def dl(path):
            if path == '/config.json':
                return json.dumps({'auth-required': False, 'dl': c.API+c.DL, 'api': c.API})
            return path.split('/')[-3].encode()
        def row(path, key, version):
            self.assertIsNone(key)
            if version == c.WITHDRAWN[1:]:
                return None
            name = path.split('/')[-1]
            return dict(name=name, yanked=False, cksum=sha256(name.encode()).hexdigest())
        get.side_effect = dl
        index.side_effect = row
        sums.return_value = [f'{sha256(n.encode()).hexdigest()}  {n}-{c.VERSION}.crate'
                             for n in c.NAMES]
        c.check()
        self.assertEqual(index.call_count, 14)
        self.assertTrue(all(i.args[0].startswith('/be/tt/') for i in index.call_args_list))
        index.reset_mock()
        version = "1.7.32-rust.8"
        sums.return_value = [f'{sha256(n.encode()).hexdigest()}  {n}-{version}.crate'
                             for n in c.CURRENT]
        c.check(version, "a"*40)
        self.assertEqual(index.call_count, 14)
        self.assertTrue(all(i.args[0].startswith('/fe/rr/') for i in index.call_args_list))
        sums.return_value.pop()
        with self.assertRaises(ValueError):
            c.check(version, "a"*40)

    @patch('registry_check.PUBLIC_READS', False)
    @patch('registry_check.request')
    def test_private_denials(self, get):
        c.check()
        self.assertEqual(get.call_count, 15)
        self.assertTrue(all(len(call.args) == 1 for call in get.call_args_list))
