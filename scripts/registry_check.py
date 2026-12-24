"""Check the approved baseline anonymously, without a registry credential."""
from hashlib import sha256
import http.client
import json

from crate_registry import API, DL, PUBLIC_READS, SERVER, entry, request
from crate_stage import OLD_NAMES as NAMES, NAMES as CURRENT
from patch import git
from patch_gate import REPO

from release_policy import ANCHORS, BASELINE, WITHDRAWN

VERSION = BASELINE[1:]
SOURCE = ANCHORS[BASELINE]


def checksums(version, source):
    conn = http.client.HTTPSConnection(SERVER[8:], timeout=30)
    try:
        conn.request('GET', f'/api/v1/repos/{REPO}/releases/tags/v{version}')
        res = conn.getresponse()
        if res.status != 200:
            raise ValueError('expected a public release')
        data = json.load(res)
        if data['target_commitish'] != source or data['tag_name'] != 'v' + version:
            raise ValueError('unexpected public release')
        return data['body'].splitlines()
    finally:
        conn.close()


def check(version=VERSION, source=SOURCE):
    public = request('/config.json')
    if PUBLIC_READS:
        if json.loads(public) != {'auth-required': False, 'api': API, 'dl': API + DL}:
            raise ValueError('unexpected public configuration')
        manifest = checksums(version, source)
    names = NAMES if 'v'+version in ANCHORS else CURRENT
    for name in names:
        idx = f'/{name[:2]}/{name[2:4]}/{name}'
        dl = f'{DL}/{name}/{version}/download'
        if PUBLIC_READS:
            if entry(idx, None, WITHDRAWN[1:]) is not None:
                raise ValueError('withdrawn version found ' + name)
            record = entry(idx, None, version)
            digest = sha256(request(dl)).hexdigest()
            if (record['name'] != name or record['yanked'] or record['cksum'] != digest
                    or f'{digest}  {name}-{version}.crate' not in manifest):
                raise ValueError('public package mismatch ' + name)
        else:
            request(idx)
            request(dl)
    print('Anonymous checks passed for seven crates, public reads:', PUBLIC_READS)


if __name__ == '__main__':
    check()
    check("1.7.32-rust.8", git("rev-parse", "refs/tags/v1.7.32-rust.8"))
