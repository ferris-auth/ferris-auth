"""Plan locally. Only publish in the manual main job."""
import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

BASE = "1.7.31"
PREFIX = f"v{BASE}+rust."


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def plan(tags, sha):
    builds = {}
    for tag, target in tags.items():
        if not tag.startswith(PREFIX):
            continue
        number = tag[len(PREFIX):]
        if not re.fullmatch("[1-9][0-9]*", number):
            raise ValueError("invalid patch sequence")
        builds[int(number)] = target
    matches = [n for n, target in builds.items() if target == sha]
    if len(matches) > 1:
        raise ValueError("duplicate builds for this revision")
    return PREFIX + str(matches[0] if matches else max(builds, default=0) + 1)


def check():
    if git("status", "--porcelain"):
        raise ValueError("dirty checkout")
    package = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]
    if package["version"] != BASE or package["publish"] is not False:
        raise ValueError("unexpected workspace configuration")
    for path in git("ls-files", "-z").split("\0"):
        if path and path not in ("Cargo.lock", "test/reference/package-lock.json"):
            if Path(path).stat().st_size >= 4000:
                raise ValueError(f"oversized file {path}")
    return git("rev-parse", "HEAD")


def local():
    tags = git("tag", "-l", PREFIX + "*").splitlines()
    return {t: git("rev-parse", f"refs/tags/{t}^{{commit}}") for t in tags}


def publish(sha):
    from release_api import release
    env = os.environ
    if (env["GITHUB_EVENT_NAME"] != "workflow_dispatch"
            or env["GITHUB_REF"] != "refs/heads/main"
            or env["GITHUB_SHA"] != sha or env["CONFIRM"] != sha):
        raise ValueError("expected explicit dispatch for tested main SHA")
    tag = plan(local(), sha)
    ref = f"refs/tags/{tag}"
    tip = git("ls-remote", "origin", "refs/heads/main").split()[0]
    if tip != sha:
        raise ValueError("stale main")
    # Git rejects a concurrent reservation for a different revision.
    git("push", "origin", f"{sha}:{ref}")
    if git("ls-remote", "origin", ref).split()[0] != sha:
        raise ValueError("wrong tag target")
    release(tag, sha, BASE)


if __name__ == "__main__":
    revision = check()
    if sys.argv[1:] == ["--publish"]:
        publish(revision)
    elif not sys.argv[1:]:
        print(plan(local(), revision), revision, "(dry run, local tags)")
    else:
        sys.exit("unexpected option")
