"""Check the approved baseline anonymously, without a registry credential."""
from hashlib import sha256
import http.client
import json

from crate_registry import API, DL, PUBLIC_READS, SERVER, entry, request
from crate_stage import NAMES
from patch_gate import REPO

from release_policy import ANCHORS, BASELINE, WITHDRAWN

VERSION = BASELINE[1:]
SOURCE = ANCHORS[BASELINE]


def checksums():
    conn = http.client.HTTPSConnection(SERVER[8:], timeout=30)
    try:
        conn.request('GET', f'/api/v1/repos/{REPO}/releases/tags/v{VERSION}')
        res = conn.getresponse()
        if res.status != 200:
            raise ValueError('expected a public release')
        data = json.load(res)
        if data['target_commitish'] != SOURCE or data['tag_name'] != 'v' + VERSION:
            raise ValueError('unexpected public release')
        return data['body'].splitlines()
    finally:
        conn.close()


def check():
    public = request('/config.json')
    if PUBLIC_READS:
        if json.loads(public) != {'auth-required': False, 'api': API, 'dl': API + DL}:
            raise ValueError('unexpected public configuration')
        manifest = checksums()
    for name in NAMES:
        idx = '/be/tt/' + name
        dl = f'{DL}/{name}/{VERSION}/download'
        if PUBLIC_READS:
            if entry(idx, None, WITHDRAWN[1:]) is not None:
                raise ValueError('withdrawn version found ' + name)
            record = entry(idx, None, VERSION)
            digest = sha256(request(dl)).hexdigest()
            if (record['name'] != name or record['yanked'] or record['cksum'] != digest
                    or f'{digest}  {name}-{VERSION}.crate' not in manifest):
                raise ValueError('public package mismatch ' + name)
        else:
            request(idx)
            request(dl)
    print('Anonymous checks passed for seven crates, public reads:', PUBLIC_READS)


if __name__ == '__main__':
    check()
