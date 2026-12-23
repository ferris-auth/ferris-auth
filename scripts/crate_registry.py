"""Only the private sparse registry. Never follow redirects or change versions."""
from hashlib import sha256
import http.client
import json

from crate_stage import API, NAMES
from patch_gate import SERVER

ROOT = API.removeprefix(SERVER)
DL = '/api/v1/crates'


def request(path, key=None, payload=None):
    conn = http.client.HTTPSConnection(SERVER[8:], timeout=30)
    try:
        headers = {'Content-Type': 'application/octet-stream'}
        if key:
            headers['Authorization'] = 'Bearer ' + key
        conn.request('PUT' if payload else 'GET', ROOT + path, payload, headers)
        r = conn.getresponse()
        data = r.read()
        if not key and r.status in (401, 403):
            return
        if key and r.status == 200:
            return data
        if key and ((payload and r.status == 409)
                    or (path.startswith('/be/tt/') and r.status == 404)):
            return b''
        raise RuntimeError(f'unexpected registry status {r.status} at {path}')
    finally:
        conn.close()


def private(key):
    request('/config.json')
    if not key or json.loads(request('/config.json', key)) != {
            'auth-required': True, 'api': API, 'dl': API + DL}:
        raise ValueError('unexpected registry configuration')


def entry(path, key, version):
    records = [json.loads(line) for line in request(path, key).splitlines()]
    matches = [row for row in records if row['vers'] == version]
    if len(matches) > 1:
        raise ValueError('duplicate index record')
    return matches[0] if matches else None


def upload(key, version, bundle):
    private(key)
    missing = []
    for name in NAMES:
        idx = '/be/tt/' + name
        dl = f'{DL}/{name}/{version}/download'
        request(idx)
        request(dl)
        actual = entry(idx, key, version)
        if actual is None:
            missing.append(name)
        elif actual != bundle[name][0]:
            raise ValueError('existing index conflict ' + name)
    lines = []
    for name in NAMES:
        expected, payload = bundle[name]
        idx = '/be/tt/' + name
        dl = f'{DL}/{name}/{version}/download'
        if name in missing:
            response = request(DL + '/new', key, payload)
            if response and json.loads(response).get('ok') is not True:
                raise ValueError('upload failed')
        if entry(idx, key, version) != expected:
            raise ValueError('incorrect sparse metadata ' + name)
        if sha256(request(dl, key)).hexdigest() != expected['cksum']:
            raise ValueError('download checksum mismatch ' + name)
        request(idx)
        request(dl)
        lines.append(f"{expected['cksum']}  {name}-{version}.crate")
        print(lines[-1], flush=True)
    return '\n'.join(lines)
