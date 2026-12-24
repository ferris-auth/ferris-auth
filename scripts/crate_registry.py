"""Only the pinned sparse registry. Never follow redirects or change versions."""
from hashlib import sha256
import http.client
import json

from crate_stage import API, NAMES, manifest_names
from patch_gate import SERVER
from release_policy import allowed

# Change only in a reviewed visibility cutover.
PUBLIC_READS = True
ROOT = API.removeprefix(SERVER)
DL = '/api/v1/crates'


def request(path, key=None, payload=None):
    if payload is not None and not key:
        raise ValueError('missing publisher')
    conn = http.client.HTTPSConnection(SERVER[8:], timeout=30)
    try:
        headers = {'Content-Type': 'application/octet-stream'}
        if key:
            headers['Authorization'] = 'Bearer ' + key
        conn.request('PUT' if payload else 'GET', ROOT + path, payload, headers)
        r = conn.getresponse()
        data = r.read()
        if not key and not PUBLIC_READS and r.status in (401, 403):
            return
        if (key or PUBLIC_READS) and r.status == 200:
            return data
        if key and ((payload and r.status == 409)
                    or (path.startswith('/fe/rr/') and r.status == 404)):
            return b''
        raise RuntimeError(f'unexpected registry status {r.status} at {path}')
    finally:
        conn.close()


def preflight(key):
    public = request('/config.json')
    expected = {'auth-required': not PUBLIC_READS, 'api': API, 'dl': API + DL}
    if (not key or json.loads(request('/config.json', key)) != expected
            or (PUBLIC_READS and json.loads(public) != expected)):
        raise ValueError('unexpected registry configuration')


def entry(path, key, version):
    records = [json.loads(line) for line in request(path, key).splitlines()]
    matches = [row for row in records if row['vers'] == version]
    if len(matches) > 1:
        raise ValueError('duplicate index record')
    return matches[0] if matches else None


def upload(key, version, bundle):
    allowed(version)
    preflight(key)
    missing = []
    for name in NAMES:
        idx = '/fe/rr/' + name
        dl = f'{DL}/{name}/{version}/download'
        if not PUBLIC_READS:
            request(idx)
            request(dl)
        actual = entry(idx, key, version)
        if actual == bundle[name][0] and sha256(request(dl, key)).hexdigest() != actual['cksum']:
            raise ValueError('existing archive checksum conflict ' + name)
        if actual is None:
            missing.append(name)
        elif actual != bundle[name][0]:
            raise ValueError('existing index conflict ' + name)
    lines = {}
    for name in NAMES:
        expected, payload = bundle[name]
        idx = '/fe/rr/' + name
        dl = f'{DL}/{name}/{version}/download'
        if name in missing:
            response = request(DL + '/new', key, payload)
            if response and json.loads(response).get('ok') is not True:
                raise ValueError('upload failed')
        if entry(idx, key, version) != expected:
            raise ValueError('incorrect sparse metadata ' + name)
        if sha256(request(dl, key)).hexdigest() != expected['cksum']:
            raise ValueError('download checksum mismatch ' + name)
        if PUBLIC_READS:
            if (entry(idx, None, version) != expected
                    or sha256(request(dl)).hexdigest() != expected['cksum']):
                raise ValueError('anonymous read mismatch ' + name)
        else:
            request(idx)
            request(dl)
        lines[name] = f"{expected['cksum']}  {name}-{version}.crate"
        print(lines[name], flush=True)
    return '\n'.join(lines[n] for n in manifest_names(version))
