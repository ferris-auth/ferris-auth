"""Verify all seven first. Only a definite upload rate limit permits a retry."""
from hashlib import sha256
import json
import time

from gh_index import aliases, record
from gh_stage import NAMES
from gh_transport import request, Limited, UPLOAD


def verify(name, version, package, bootstrap):
    digest, frame = package
    raw = request("index.crates.io", f"/fe/rr/{name}")
    if raw is None:
        if not bootstrap:
            raise ValueError("expected an existing crate")
        return False
    rows = [json.loads(line) for line in raw.splitlines()]
    if not rows or any(row["name"] != name for row in rows):
        raise ValueError("unexpected crate identity")
    matches = [r for r in rows if r["vers"] == version]
    if not matches:
        if bootstrap:
            raise ValueError("bootstrap is only for new crates")
        return False
    row, = matches
    staged = record(digest, frame)
    if (row.get("rust_version") != staged["rust_version"]
            or row["yanked"] is not False or row["cksum"] != digest
            or aliases(row) != aliases(staged)):
        raise ValueError(f"conflicting or yanked {name}")
    archive = request("static.crates.io", f"/crates/{name}/{name}-{version}.crate")
    if archive is None or sha256(archive).hexdigest() != digest:
        raise ValueError("indexed archive missing or mismatched")
    return True


def sync(version, packages, token=None, *, bootstrap=False, current=None):
    if tuple(packages) != NAMES or bootstrap != (version == "1.7.32-rust.9"):
        raise ValueError("unexpected package set or mode")

    def exists(name):
        return verify(name, version, packages[name], bootstrap)

    missing = [n for n in packages if not exists(n)]
    if missing and (not token or current is None):
        raise ValueError("missing packages")
    deadline = time.monotonic() + (5400 if bootstrap else 480)
    for name in missing:
        digest, frame = packages[name]
        for attempt in range(12):
            if exists(name):
                break
            current()
            if time.monotonic() >= deadline:
                raise TimeoutError("resume from verified versions")
            try:
                reply = json.loads(request(*UPLOAD, frame, token))
            except Limited as error:
                seconds, = error.args
                if time.monotonic() + seconds >= deadline:
                    raise TimeoutError("wait for the rate limit before resuming")
                print("Rate limited, waiting", seconds, "seconds", flush=True)
                time.sleep(seconds)
                continue
            if not isinstance(reply, dict) or reply.get("errors"):
                raise ValueError("upload failed")
            for _ in range(30):
                time.sleep(5)
                if exists(name):
                    break
            else:
                raise TimeoutError("check registry propagation before retrying")
            print("Published", name, version, digest, flush=True)
            break
        else:
            raise TimeoutError("too many rate limits")
