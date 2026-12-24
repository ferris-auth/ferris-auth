"""Plan locally or publish a tested main revision."""
from hashlib import sha256
import os
import subprocess
import sys
import tomllib
from pathlib import Path

from release_sequence import BASE, PREFIX, plan


def git(*args):
    return subprocess.check_output(["git", *args], text=True, env={
        k: v for k, v in os.environ.items() if k not in ('CARGO_REGISTRY_PUBLISHER', 'JOB_TOKEN')
    }).strip()


# Generated website assets only. Changes require reviewing the new bytes.
MEDIA = {
    "docs/website/static/assets/wheel/light.svg":
        "f37aaa3692bee900c8804f65f9d8dfa0f533b59d60bb8ac448ff60528c7d98ef",
    "docs/website/static/assets/wheel/dark.svg":
        "0ac52d97a51d37d026ab6b325ec16aaeab5967c63854b81eef1f1054376008ec",
}


def check_file(path, root=Path(".")):
    file = root / path
    if path in MEDIA:
        if (file.is_symlink() or not file.is_file() or file.stat().st_size > 65536
                or sha256(file.read_bytes()).hexdigest() != MEDIA[path]):
            raise ValueError(f"unapproved media {path}")
    elif file.stat().st_size >= 4000:
        raise ValueError(f"oversized file {path}")


def check():
    if git("status", "--porcelain"):
        raise ValueError("dirty checkout")
    package = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]
    if package["version"] != BASE or package["publish"] is not False:
        raise ValueError("unexpected workspace configuration")
    for path in git("ls-files", "-z").split("\0"):
        if path and path not in ("Cargo.lock", "test/reference/package-lock.json"):
            check_file(path)
    return git("rev-parse", "HEAD")


def local():
    tags = git("tag", "-l", PREFIX + "*").splitlines()
    return {t: git("rev-parse", f"refs/tags/{t}^{{commit}}") for t in tags}


if __name__ == "__main__":
    revision = check()
    if sys.argv[1:] == ["--publish"]:
        from publish_patch import publish
        from crate_registry import preflight
        from release_policy import publisher
        publisher(os.environ["CARGO_REGISTRY_PUBLISHER"])
        preflight(os.environ['CARGO_REGISTRY_PUBLISHER'])
        publish(revision)
    elif sys.argv[1:] == ["--gate"]:
        from patch_gate import outputs
        outputs(revision, git)
    elif not sys.argv[1:]:
        print(plan(local(), revision), revision, "(dry run, local tags)")
    else:
        sys.exit("unexpected option")
