"""Immutable release anchors and minimum redistributable Cargo version."""
import http.client
import json
import os
import re

from patch import PREFIX
from patch_gate import SERVER

WITHDRAWN = PREFIX + '2'
BASELINE = PREFIX + '3'
ANCHORS = {
    WITHDRAWN: '6ee9e31c72f8061c9d7ecd94d9ce2aab7cb1a180',
    BASELINE: '90e1820099904396a5c6b08934841b0a71de496e',
}


def allowed(version):
    suffix = version.removeprefix(PREFIX[1:])
    if (suffix == version or not re.fullmatch('[1-9][0-9]*', suffix)
            or int(suffix) < 3):
        raise ValueError('withdrawn or invalid Cargo version')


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
