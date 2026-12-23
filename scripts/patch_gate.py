"""Only code-changing main pushes or an exact, explicit main dispatch can publish."""
import json
import os
from pathlib import Path
import re

REPO = 'privatedevelopment/better-auth-rust'
SERVER = 'https://privatedevelopment.xyz'
MAIN = 'refs/heads/main'


def code(path):
    return path in ('Cargo.toml', 'Cargo.lock') or (
        path.startswith('packages/') and not path.lower().endswith(('.md', '.rst', '.mdx')))


def gate(sha, git):
    env = os.environ
    if (env['GITHUB_REPOSITORY'] != REPO or env['GITHUB_SERVER_URL'].rstrip('/') != SERVER
            or env['GITHUB_REF'] != MAIN or env['GITHUB_SHA'] != sha
            or not re.fullmatch('[0-9a-f]{40}', sha)):
        raise ValueError('unexpected repository, ref or revision')
    confirm, retry = env.get('CONFIRM', ''), env.get('RETRY', '')
    if env['GITHUB_EVENT_NAME'] == 'workflow_dispatch':
        if confirm == 'dry-run' and not retry:
            return True, False
        if confirm != sha or (retry and not re.fullmatch('[0-9a-f]{40}', retry)):
            raise ValueError('confirm the full tested main SHA')
        return True, True
    if env['GITHUB_EVENT_NAME'] != 'push' or confirm or retry:
        raise ValueError('unexpected event')
    event = json.loads(Path(env['GITHUB_EVENT_PATH']).read_text())
    before = event['before']
    if (event['ref'] != MAIN or event['after'] != sha
            or not re.fullmatch('[0-9a-f]{40}', before) or before == '0'*40):
        raise ValueError('unexpected push range')
    git('merge-base', '--is-ancestor', before, sha)
    changed = changes(before, sha, git)
    return changed, changed


def outputs(sha, git):
    test, publish = gate(sha, git)
    with open(os.environ['GITHUB_OUTPUT'], 'a') as out:
        print('test=' + ('yes' if test else 'no'), file=out)
        print('publish=' + ('yes' if publish else 'no'), file=out)

def changes(before, sha, git):
    paths = git('diff', '--no-renames', '--name-only', '-z', before, sha, '--')
    return any(code(path) for path in paths.split('\0'))
