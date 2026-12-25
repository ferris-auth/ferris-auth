"""Only render review-approved Markdown at verified release revisions."""
from dataclasses import dataclass
import subprocess
from source import HOME, PROJECT, TAG, inventory, read_docs


@dataclass(frozen=True)
class Release:
    tag: str
    sha: str
    link: str
    historical: bool = False


GITEA = Release(
    'v1.7.32-rust.8', 'f2ea5005f9afe1fc83480452758e74ba8b696c03',
    'https://privatedevelopment.xyz/ferris-auth/ferris-auth/releases/tag/v1.7.32-rust.8',
    historical=True,
)
PUBLISHED = {
    'v1.7.32-rust.9': 'fed3b5528599ebef14cf9ce44bd3d0fa31348439',
    'v1.7.32-rust.10': '8a278c7105bda17ef48b0aba603a709370433bea',
}


def catalog():
    official = inventory()
    if any(official.get(tag) != sha for tag, sha in PUBLISHED.items()):
        raise ValueError('Previously published release missing or moved')
    releases = [Release(tag, sha, HOME+'/releases/tag/'+tag) for tag, sha in official.items()]
    if GITEA.tag in official:
        raise ValueError('Historical release tag collides with a GitHub release')
    archives = sorted([*releases, GITEA], key=lambda r: tuple(map(int, TAG.fullmatch(r.tag).groups())),
                      reverse=True)
    return archives


def ensure_commits(releases):
    missing = []
    for release in releases:
        result = subprocess.run(['git', 'cat-file', '-e', release.sha+'^{commit}'],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        if result.returncode:
            missing.append(release.sha)
    if missing:
        subprocess.run(['git', 'fetch', '--depth=1', '--no-tags', '--no-write-fetch-head',
                        HOME+'.git', *missing], check=True)


def docs_snapshot(entry):
    def read(filename):
        data = subprocess.check_output(['git', 'show', entry.sha+':'+filename])
        if len(data) > 128_000:
            raise ValueError('Archived docs input is too large')
        return data

    return read_docs(read, partial=True)
