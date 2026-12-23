import re
from .transport import fetch, BUILTINS


def npm(name):
    if not re.fullmatch(r'(?:@[a-z0-9_.-]+/)?[a-z0-9_.-]+', name):
        raise ValueError
    url = 'https://registry.npmjs.org/' + name.replace('/', '%2F')
    data, _ = fetch(url, BUILTINS)
    if data['name'] != name:
        raise ValueError
    return ([v for v, r in data['versions'].items() if not r.get('deprecated')],
            'https://www.npmjs.com/package/' + name)


def cargo(name):
    if not re.fullmatch(r'[a-zA-Z0-9_-]+', name):
        raise ValueError
    n = name.lower()
    path = str(len(n)) if len(n)<3 else '3/'+n[0] if len(n)==3 else n[:2]+'/'+n[2:4]
    data, _ = fetch(f'https://index.crates.io/{path}/{n}', BUILTINS, True)
    return ([r['vers'] for r in data if r['name']==name and r['yanked'] is False],
            'https://crates.io/crates/' + name)


def github(repo):
    if not re.fullmatch(r'[A-Za-z0-9_-]+/[A-Za-z0-9_.-]+', repo):
        raise ValueError
    versions = []
    for page in range(1, 11):
        data, headers = fetch(f'https://api.github.com/repos/{repo}/releases?per_page=100&page={page}', BUILTINS)
        versions.extend(row['tag_name'] for row in data
                        if row['draft'] is False and row['prerelease'] is False)
        if 'rel="next"' not in headers.get('link',''):
            return versions, f'https://github.com/{repo}/releases'
    raise ValueError('release pages exceeded')
