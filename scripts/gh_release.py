"""The privileged job revalidates the unprivileged plan on a fresh runner."""
import hashlib
import json
import os
from pathlib import Path
import sys

from gh_api import previous, notes, release, request, reserve
from gh_archives import bundle
from gh_consumer import resolve
from gh_gate import ANCHOR, decide, eligible, policy
from gh_registry import sync
from gh_stage import build
from patch import check, git
from release_sequence import order


def local(sha, mode):
    history = {tag: git("rev-parse", f"refs/tags/{tag}^{{commit}}")
               for tag in git("tag", "-l", "v*-rust.*").splitlines()}
    tag = decide(history, sha, mode, git)
    last = max((t for t in history if t != tag), key=order)
    if git("merge-base", sha, history[last]) != history[last]:
        raise ValueError("unrelated history")
    return tag, last, history[last]


def main(command):
    env = os.environ
    app = env.pop("RELEASE_TOKEN", "")
    cargo = env.pop("PUBLISH_TOKEN", "")
    reader = env.pop("CHECK_TOKEN", "")
    sha = check()
    event = json.loads(Path(env["GITHUB_EVENT_PATH"]).read_text())
    mode = policy(env, sha, event)
    tag, last, target = local(sha, mode)
    if not tag and command == "plan":
        print("No automatic release for this revision")
        return
    if not tag or git("merge-base", sha, ANCHOR) != git("rev-parse", ANCHOR):
        raise ValueError("unexpected history")
    version = tag[1:]
    bootstrap = mode == "bootstrap"
    read_only = mode in ("dry-run", "smoke")
    if not read_only and (version == "1.7.32-rust.9") != bootstrap:
        raise ValueError("first version requires owner bootstrap")
    packages = bundle(version, build(sha, version))
    body = notes(tag, sha, packages)
    digest = hashlib.sha256(body.encode()).hexdigest()

    def current(wait=False):
        def get(path):
            return request(reader, path)
        eligible(get, sha, wait)
        ref = get("/git/ref/tags/" + tag)
        if ref and (ref["object"]["type"] != "commit" or ref["object"]["sha"] != sha):
            raise ValueError("tag conflict")
        if last != ANCHOR:
            previous(get, last, target)

    if command == "plan":
        resolve(version, packages, compile=True)
        print(body)
        if mode in ("dry-run", "smoke"):
            return
        current(mode == "auto")
        with open(env["GITHUB_OUTPUT"], "a") as out:
            print("approved=" + digest, file=out)
        return
    if read_only or digest != env["APPROVED"]:
        raise ValueError("unapproved release")
    current()
    if command == "upload" and cargo and not app:
        sync(version, packages, cargo, bootstrap=bootstrap, current=current)
    elif command == "finish" and not cargo and app and env["APP_SLUG"] == "ferris-release":
        def call(*args):
            return request(app, *args)
        sync(version, packages, bootstrap=bootstrap)
        current()
        reserve(call, tag, sha)
        release(call, tag, sha, body)
    else:
        raise ValueError("credentials do not match stage")


if __name__ == "__main__":
    main(sys.argv[1])
