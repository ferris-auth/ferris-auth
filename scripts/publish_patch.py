"""Reserve an immutable lightweight tag and verify the private Gitea prerelease."""
import os

from patch import BASE, PREFIX, git, plan
from patch_gate import MAIN, REPO, gate, changes
from release_api import request, release


def remote():
    refs = {}
    for line in git('ls-remote', 'origin', MAIN, 'refs/tags/' + PREFIX + '*').splitlines():
        value, ref = line.split()
        if ref in refs:
            raise ValueError('ambiguous refs')
        refs[ref] = value
    tip = refs.pop(MAIN)
    tags = {ref.removeprefix('refs/tags/'): sha for ref, sha in refs.items()}
    plan(tags, tip)  # reject malformed numbers, peeled annotated tags and duplicates
    if any(PREFIX + str(i) not in tags for i in range(1, len(tags) + 1)):
        raise ValueError('patch sequence gap')
    return tip, tags


def current(sha, tip):
    if sha != tip:
        git('fetch', '--no-tags', 'origin', MAIN)
        if git('rev-parse', 'FETCH_HEAD') != tip:
            raise ValueError('main advanced during verification')
        git('merge-base', '--is-ancestor', sha, tip)
        if changes(sha, tip, git):
            raise ValueError('newer code on main; check the newer run')
        print('No package changes since tested SHA; retaining original target')


def publish(sha):
    if not gate(sha, git)[1]:
        raise ValueError('not a publication event')
    repo = request('')
    if not repo or repo.get('private') is not True or repo.get('full_name') != REPO:
        raise ValueError('not the expected private repository')
    tip, tags = remote()
    retry = os.environ.get('RETRY') or sha
    tag = plan(tags, retry)
    if retry != sha:
        git('merge-base', '--is-ancestor', retry, sha)
        if tags.get(tag) != retry:
            raise ValueError('retry requires an existing reservation')
    if tag not in tags:
        current(sha, tip)
        if tags:
            last = PREFIX + str(len(tags))
            previous = tags[last]
            git('merge-base', '--is-ancestor', previous, sha)
            release(last, previous, BASE, create=False)
            if not changes(previous, sha, git):
                print('Package content already released')
                return
        latest, reservations = remote()
        if reservations != tags:
            raise ValueError('patch refs changed; retry')
        if latest != tip:
            current(sha, latest)
        # Non-forced creation serializes competing revisions for this number.
        git('push', '--no-follow-tags', 'origin', f'{sha}:refs/tags/{tag}')
    if remote()[1].get(tag) != retry:
        raise ValueError('wrong tag target')
    release(tag, retry, BASE)
    if remote()[1].get(tag) != retry:
        raise ValueError('tag changed during release')
