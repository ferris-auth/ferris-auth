"""Track upstream releases in this Gitea repository only."""
import http.client
import json
import os

from patch_gate import MAIN, REPO, SERVER
from upstream_releases import baseline, numeric, URL

PATH = '/api/v1/repos/' + REPO + '/issues'


def request(query='', body=None):
    key = os.environ['JOB_TOKEN']
    if not key:
        raise ValueError('missing Gitea job token')
    conn = http.client.HTTPSConnection(SERVER[8:], timeout=30)
    try:
        headers = {'Authorization': 'token ' + key, 'Content-Type': 'application/json'}
        conn.request('POST' if body else 'GET', PATH + query,
                     json.dumps(body) if body else None, headers)
        res = conn.getresponse()
        if res.status != (201 if body else 200):
            raise RuntimeError(f'Gitea issue API returned HTTP {res.status}')
        return json.load(res)
    finally:
        conn.close()


def tracked():
    rows = []
    seen = set()
    for n in range(1, 1001):
        page = request(f'?state=all&type=issues&limit=50&page={n}')
        if not isinstance(page, list):
            raise ValueError('invalid issue list')
        if not page:
            return rows
        for item in page:
            if item['id'] in seen:
                raise ValueError('unstable issue pagination')
            seen.add(item['id'])
            if item.get('pull_request') is None:
                rows.append((item['title'], item.get('body') or ''))
    raise RuntimeError('issue pagination limit reached')


def proposal(base, v):
    if numeric(v) <= numeric(base):
        raise ValueError("expected newer stable release")
    title = f'Review Better Auth v{v} for the Rust port'
    marker = f'<!-- better-auth-upstream:v{v} -->'
    body = f"""{marker}
The Rust workspace targets v{base}. Review [Better Auth v{v}]({URL}{v}) for the next port update.

- [ ] Review the changelog and compare changes since v{base}.
- [ ] Check API, plugin and adapter parity. Record remaining gaps.
- [ ] Run locked workspace tests on the direct and SeaORM paths and update parity fixtures.
- [ ] Review attribution and verify both MIT notices in each crate.
"""
    return dict(title=title, body=body), marker


def track(versions, dry):
    base = baseline()
    if not isinstance(versions, list) or any(numeric(v) <= numeric(base) for v in versions):
        raise ValueError('invalid release list')
    for v in sorted(set(versions), key=numeric):
        payload, marker = proposal(base, v)
        title = payload['title']
        if any(t == title or marker in b for t, b in tracked()):
            print('Already tracked', v)
            continue
        if dry:
            print('Would create', title)
            continue
        issue = request(body=payload)
        if (issue.get('pull_request') is not None or marker not in issue['body']
                or issue['title'] != title or not isinstance(issue['number'], int)):
            raise ValueError('unexpected issue response, check Gitea before retry')
        print('Created', f"{SERVER}/{REPO}/issues/{issue['number']}")


def mode(env):
    if (env['GITHUB_REPOSITORY'] != REPO or env['GITHUB_REF'] != MAIN
            or env['GITHUB_SERVER_URL'].rstrip('/') != SERVER):
        raise ValueError('unexpected repository or ref')
    event = env['GITHUB_EVENT_NAME']
    if event == 'schedule':
        return False
    if event == 'workflow_dispatch' and env['MODE'] in ('dry-run', 'create'):
        return env['MODE'] == 'dry-run'
    raise ValueError('unexpected trigger or mode')


if __name__ == '__main__':
    track(json.loads(os.environ['VERSIONS']), mode(os.environ))
