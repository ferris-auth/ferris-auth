"""Read only approved public release data. Never download executable content."""
import hashlib
import http.client
import json
import re

PROJECT = 'ferris-auth/ferris-auth'
HOME = 'https://github.com/' + PROJECT
SLUGS = ('index setup client api username passkey 2fa last-login-method organization '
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


def inventory():
    repo = api('')
    if (repo['id'] != 1510247397 or repo['private'] or repo['owner']['id'] != 373191299
            or repo['full_name'] != PROJECT):
        raise ValueError('Unexpected source')
    found = {}
    for page in range(1, 11):
        rows = api(f'/releases?per_page=100&page={page}')
        for row in rows:
            tag, sha = row['tag_name'], row['target_commitish']
            if not TAG.fullmatch(tag) or row['draft'] or not row.get('published_at'):
                continue
            if (row['author']['login'], row['author']['type']) != ('ferris-release[bot]', 'Bot'):
                continue
            if not re.fullmatch('[a-f0-9]{40}', sha) or tag in found:
                raise ValueError('Invalid published release revision')
            ref = api('/git/ref/tags/' + tag)['object']
            if ref['type'] != 'commit' or ref['sha'] != sha:
                raise ValueError('Tag mismatch')
            found[tag] = sha
        if len(rows) < 100:
            if not found:
                raise ValueError('No verified published releases')
            return found
    raise ValueError('Release listing exceeded its page limit')


def path(slug):
    if slug == 'client':
        return 'docs/content/docs/concepts/client.md'
    if slug in ('index', 'setup', 'api'):
        return 'docs/site/pages/' + slug + '.md'
    name = 'api-key/index' if slug == 'api-key' else slug
    return 'docs/content/docs/plugins/' + name + '.md'


def read_docs(get, *, partial=False):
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

    pages = {s: read('pages/' + s + '.md', path(s)) for s in SLUGS
             if not partial or 'pages/' + s + '.md' in manifest}
    if 'index' not in pages:
        raise ValueError('Archived release needs a reviewed docs index')
    licenses = [read(f, f) for f in ('LICENSE', 'LICENSE-BETTER-AUTH.md')]
    return pages, '\n\n'.join(licenses) + '\n'
