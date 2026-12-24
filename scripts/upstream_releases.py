"""Read official releases through the tracked baseline anonymously. Pass only validated versions."""
import http.client
import json
import os
from pathlib import Path
import re
import tomllib

CORE = re.compile(r'(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)')
URL = 'https://github.com/better-auth/better-auth/releases/tag/v'


def numeric(version):
    match = CORE.fullmatch(version)
    if not match:
        raise ValueError('expected a stable core version')
    return tuple(map(int, match.groups()))


def baseline():
    with Path('Cargo.toml').open('rb') as f:
        base = tomllib.load(f)['workspace']['package']['version']
    numeric(base)
    return base


class Limited(RuntimeError):
    pass


def page(number):
    conn = http.client.HTTPSConnection('api.github.com', timeout=30)
    try:
        path = f'/repos/better-auth/better-auth/releases?per_page=100&page={number}'
        conn.request('GET', path, headers={'User-Agent': 'ferris-auth-release-watch',
                                          'Accept': 'application/vnd.github+json'})
        res = conn.getresponse()
        if res.status in (403, 429):
            raise Limited()
        if res.status != 200:
            raise RuntimeError(f'GitHub releases page {number} returned HTTP {res.status}')
        return json.load(res), 'rel="next"' in (res.getheader('Link') or '')
    finally:
        conn.close()


def candidates(base):
    found = set()
    seen = set()
    covered = False
    for n in range(1, 11):
        try:
            rows, more = page(n)
        except Limited:
            from gh_public import listing
            return listing(base)
        if not isinstance(rows, list) or not rows:
            raise ValueError('empty or invalid GitHub releases page')
        if all(row['id'] in seen for row in rows):
            raise ValueError('repeated GitHub page')
        for row in rows:
            seen.add(row['id'])
            tag = row['tag_name']
            if (row['draft'] is not False or row['prerelease'] is not False
                    or not row['published_at'] or not tag.startswith('v')
                    or not CORE.fullmatch(tag[1:])):
                continue
            version = tag[1:]
            if row['html_url'] != URL + version:
                raise ValueError('unexpected upstream release URL')
            covered |= version == base
            if numeric(version) > numeric(base):
                found.add(version)
        # GitHub advertises a next page even beyond its 1,000-result cap.
        if not more or covered:
            print(f'Checked {n} GitHub pages against v{base}, {len(found)} newer stable releases')
            return sorted(found, key=numeric)
    raise RuntimeError('upstream base outside the first 1,000 releases')


if __name__ == '__main__':
    versions = candidates(baseline())
    with open(os.environ['GITHUB_OUTPUT'], 'a') as output:
        print('versions=' + json.dumps(versions, separators=(',', ':')), file=output)
