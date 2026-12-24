"""Read only approved public release data. Never download executable content."""
import hashlib
import http.client
import json
import re

PROJECT = 'ferris-auth/ferris-auth'
HOME = 'https://github.com/' + PROJECT
SLUGS = ('index setup api username passkey 2fa last-login-method organization '
         'admin api-key jwt mcp phone-number agent-auth').split()
TAG = re.compile(r'v([0-9]+)\.([0-9]+)\.([0-9]+)-rust\.([1-9][0-9]*)')


def fetch(host, path, cap=2_000_000):
    client = http.client.HTTPSConnection(host, timeout=20)
    try:
        client.request('GET', '/' + path, headers={'User-Agent': 'ferris-auth-pages'})
        response = client.getresponse()
        data = response.read(cap + 1)
        if response.status != 200 or len(data) > cap:
            raise ValueError(f'Invalid response {response.status} for {path}')
        return data
    finally:
        client.close()


def api(path):
    return json.loads(fetch('api.github.com', 'repos/' + PROJECT + path))


def select(rows):
    found = {}
    for row in rows:
        m = TAG.fullmatch(row['tag_name'])
        if not m or row['draft'] or not row.get('published_at'):
            continue
        if (row['author']['login'] != 'ferris-release[bot]' or
                row['author']['type'] != 'Bot'):
            continue
        found[tuple(map(int, m.groups()))] = row
    latest = found[max(found)]
    tag, sha = latest['tag_name'], latest['target_commitish']
    if not re.fullmatch('[a-f0-9]{40}', sha):
        raise ValueError('Release requires a full revision')
    return tag, sha


def release():
    repo = api('')
    if repo['id'] != 1510247397 or repo['private'] or repo['owner']['id'] != 373191299:
        raise ValueError('Unexpected source')
    tag, sha = select(api('/releases?per_page=100'))
    ref = api('/git/ref/tags/' + tag)
    if ref['object']['type'] != 'commit' or ref['object']['sha'] != sha:
        raise ValueError('Tag mismatch')
    return tag, sha


def path(slug):
    if slug in SLUGS[:3]:
        return 'docs/site/pages/' + slug + '.md'
    name = 'api-key/index' if slug == 'api-key' else slug
    return 'docs/content/docs/plugins/' + name + '.md'


def read_docs(get):
    manifest = {}
    for line in get('docs/site/approved.txt').decode().splitlines():
        digest, name = line.split('  ')
        if name in manifest or not re.fullmatch('[a-f0-9]{64}', digest):
            raise ValueError('Bad manifest')
        manifest[name] = digest

    def read(key, filename):
        data = get(filename)
        if hashlib.sha256(data).hexdigest() != manifest[key]:
            raise ValueError('Unreviewed change in ' + key)
        return data.decode().strip()

    pages = {s: read('pages/' + s + '.md', path(s)) for s in SLUGS}
    licenses = [read(f, f) for f in ('LICENSE', 'LICENSE-BETTER-AUTH.md')]
    return pages, '\n\n'.join(licenses) + '\n'
