"""Reserve an immutable lightweight tag and verify the Gitea prerelease."""
import os

from patch import BASE, PREFIX, git, plan
from patch_gate import MAIN, REPO, gate, changes
from release_api import request
from crate_release import release
import crate_registry as registry
from release_policy import ANCHORS, allowed

ORIGINAL = {
    'v1.7.31': '9e4945724aa36513d55262fe61982c152e0a1082',
    'v1.7.31^{}': 'a64e8e474aa44f23139b256cff9283288b80f58b',
    'v1.7.31+rust.1': 'e4bc196012eb7a70e5c637ac611584e41f7bb174',
}


def remote():
    refs = {}
    for line in git('ls-remote', 'origin', MAIN, 'refs/tags/v' + BASE + '*').splitlines():
        value, ref = line.split()
        if ref in refs:
            raise ValueError('ambiguous refs')
        refs[ref] = value
    tip = refs.pop(MAIN)
    tags = {ref.removeprefix('refs/tags/'): sha for ref, sha in refs.items()}
    for tag, target in ORIGINAL.items():
        if tags.pop(tag, None) != target:
            raise ValueError('legacy tag changed')
    if any(not tag.startswith(PREFIX) for tag in tags):
        raise ValueError('unexpected patch tag')
    if any(tags.get(tag) != sha for tag, sha in ANCHORS.items()):
        raise ValueError('registry release anchor changed')
    plan(tags, tip)  # reject malformed numbers, peeled annotated tags and duplicates
    if any(PREFIX + str(i) not in tags for i in range(2, len(tags) + 2)):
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
    owner = (repo or {}).get('owner', {})
    if (not repo or repo.get('id') != 11 or repo.get('full_name') != REPO
            or owner.get('id') != 7 or owner.get('login') != 'privatedevelopment'
            or repo.get('private') is not (not registry.PUBLIC_READS)):
        raise ValueError('unexpected repository or visibility')
    tip, tags = remote()
    retry = os.environ.get('RETRY') or sha
    tag = plan(tags, retry)
    allowed(tag[1:])
    if retry != sha:
        git('merge-base', '--is-ancestor', retry, sha)
        if tags.get(tag) != retry:
            raise ValueError('retry requires an existing reservation')
    if tag not in tags:
        current(sha, tip)
        if tags:
            last = PREFIX + str(len(tags) + 1)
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
