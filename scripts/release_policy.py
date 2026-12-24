"""Immutable release anchors and minimum redistributable Cargo version."""
import http.client
import json
import os

from release_sequence import BASE, LEGACY, parts
from patch_gate import SERVER

WITHDRAWN = 'v1.7.31-rust.2'
BASELINE = 'v1.7.31-rust.3'
ANCHORS = {
    WITHDRAWN: '6ee9e31c72f8061c9d7ecd94d9ce2aab7cb1a180',
    BASELINE: '90e1820099904396a5c6b08934841b0a71de496e',
    'v1.7.32-rust.1': 'bb55727461ef1e9db0874c9934bd3390e98056a1',
    'v1.7.32-rust.2': '67c8630ef2d28b1eceae217cbf2f34a92f2c9d7c',
    'v1.7.32-rust.3': '0b2fd165d3d250f369b40b4f53a18f83b37d6843',
    'v1.7.32-rust.4': '0e64da626d24fa2327661553fd613c45ae8106fe',
    'v1.7.32-rust.5': 'ad61e769e95053b1ffa65ca590d734fa2263ac6f',
    'v1.7.32-rust.6': '451eea57731402049205960cb89f69762553e78b',
    'v1.7.32-rust.7': 'f7c525df766da38af0b83c01287f1c67109afbdd',
}


def allowed(version):
    base, _ = parts('v' + version)
    if base != BASE or base == LEGACY or "v"+version in ANCHORS:
        raise ValueError('withdrawn or inactive Cargo version')


def publisher(key):
    if not key:
        raise ValueError('missing publisher')
    conn = http.client.HTTPSConnection(SERVER[8:], timeout=25)
    try:
        conn.request('GET', '/api/v1/token', headers={'Authorization': 'Bearer ' + key})
        response = conn.getresponse()
        if response.status != 200:
            raise ValueError('publisher authentication failed')
        data = json.load(response)
        if (data['user'] != {'id': 8, 'login': 'better-auth-rust-bot'}
                or data['scopes'] != ['write:package']):
            raise ValueError('unexpected publisher identity or scope')
    finally:
        conn.close()


if __name__ == '__main__':
    publisher(os.environ.pop('CARGO_REGISTRY_PUBLISHER'))
    print('Publisher identity and package scope verified')
