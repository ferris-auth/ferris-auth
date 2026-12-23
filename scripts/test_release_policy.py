import io
import json
from pathlib import Path
import tarfile
from unittest import TestCase
from unittest.mock import patch

import crate_meta
import crate_registry
import crate_release
import release_policy as policy
from patch import BASE


class Policy(TestCase):
    @patch('crate_registry.request')
    def test_retired(self, request):
        for suffix in ('1', '2', '02', '0', '2+1', '3.1'):
            version = BASE + '-rust.' + suffix
            with self.assertRaises(ValueError):
                crate_registry.upload('fixture', version, {})
        with self.assertRaises(ValueError):
            crate_release.release(policy.WITHDRAWN, policy.ANCHORS[policy.WITHDRAWN], BASE)
        request.assert_not_called()
        for suffix in ('3', '4', '10'):
            policy.allowed(BASE + '-rust.' + suffix)

    @patch('release_policy.http.client.HTTPSConnection')
    def test_publisher(self, connect):
        response = connect.return_value.getresponse.return_value
        response.status = 200
        owner = dict(id=8, login='better-auth-rust-bot')
        token = dict(id=123, name='fixture', scopes=['write:package'], user=owner,
                     created_at='2026-01-01T00:00:00Z', last_used_at='2026-01-01T00:00:00Z')
        response.read.return_value = json.dumps(token)
        policy.publisher('fixture')
        connect.return_value.request.assert_called_once_with(
            'GET', '/api/v1/token', headers={'Authorization': 'Bearer fixture'})
        for changes in [dict(user=dict(owner, id=9)), dict(scopes=['read:package']),
                        dict(user=dict(owner, login='other-bot')),
                        dict(scopes=['write:package', 'write:repository'])]:
            response.read.return_value = json.dumps(token | changes)
            with self.assertRaises(ValueError):
                policy.publisher('fixture')
        response.status = 401
        with self.assertRaises(ValueError):
            policy.publisher('fixture')

    def test_notices(self):
        name = 'better-auth'
        version = policy.BASELINE[1:]
        for missing in ('LICENSE', 'LICENSE-BETTER-AUTH.md'):
            for omit in (True, False):
                data = io.BytesIO()
                with tarfile.open(fileobj=data, mode='w:gz') as tar:
                    for file in ('LICENSE', 'LICENSE-BETTER-AUTH.md'):
                        if missing == file and omit:
                            continue
                        contents = b'wrong' if missing == file else Path(file).read_bytes()
                        info = tarfile.TarInfo(f'{name}-{version}/{file}')
                        info.size = len(contents)
                        tar.addfile(info, io.BytesIO(contents))
                with self.assertRaisesRegex(ValueError, 'license notice'):
                    crate_meta.prepare(name, version, data.getvalue())
