import re
from hashlib import sha256


def number(value):
    if isinstance(value, str) and re.fullmatch(r'v?(?:0|[1-9][0-9]{0,8})(?:\.(?:0|[1-9][0-9]{0,8})){2}', value):
        return tuple(map(int, value.removeprefix('v').split('.')))


def choose(current, versions, track):
    base = number(current)
    if base is None:
        raise ValueError('expected stable version')
    depth = {'stable': 0, 'major': 1, 'minor': 2}[track]
    values = [n for v in versions if (n := number(v))]
    if not values:
        raise ValueError('no stable releases')
    best = max((n for n in values if n[:depth] == base[:depth]), default=base)
    if best > base:
        return '.'.join(map(str, best))


def marker(key, version):
    digest = sha256(f'{key}@{version}'.encode()).hexdigest()
    return f'<!-- depwatch:v1:{digest} -->'


def external(name):
    return (re.fullmatch(r'[@A-Za-z0-9][A-Za-z0-9@._/-]{0,136}', name)
            and not any(x in name.lower() for x in (
                'privatehosting','privateinference','privateanalytics','privatedevelopment',
                'opendatacenter','meatbag','muncherelli','internal','localhost')))
