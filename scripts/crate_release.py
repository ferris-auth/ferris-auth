"""Keep package credentials out of all build and test processes."""
import os

from crate_stage import build
from release_policy import allowed
from crate_meta import bundle
from crate_registry import upload
from release_api import release as notes


def release(tag, sha, base, *, create=True):
    if not create:
        return notes(tag, sha, base, create=False)
    version = tag[1:]
    allowed(version)
    key = os.environ.pop('CARGO_REGISTRY_PUBLISHER')
    job = os.environ.pop('JOB_TOKEN')
    packages = bundle(version, build(sha, version))
    sums = upload(key, version, packages)
    os.environ['JOB_TOKEN'] = job
    notes(tag, sha, base, checksums=sums)
