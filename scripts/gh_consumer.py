"""Resolve the seven actual archives in an isolated, offline crates.io fixture."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import tomllib

from gh_index import record, decode
from gh_stage import NAMES

SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
CACHE = "index.crates.io-1949cf8c6b5b557f"


def index(path, name):
    sub = str(len(name)) if len(name) < 3 else (
        "3/" + name[0] if len(name) == 3 else name[:2] + "/" + name[2:4])
    return path / sub.lower() / name.lower()


def external(reg):
    home = Path(os.environ.get("CARGO_HOME", Path.home()/".cargo")).absolute()/"registry"
    for item in tomllib.loads(Path("Cargo.lock").read_text())["package"]:
        name, v = item["name"], item["version"]
        if name in NAMES:
            continue
        if item["source"] != SOURCE:
            raise ValueError("unexpected lockfile source")
        path = index(reg/"index", name)
        path.parent.mkdir(parents=True, exist_ok=True)
        data = index(home/"index"/CACHE/".cache", name).read_bytes().split(b"\0")
        row = data[data.index(v.encode()) + 1]
        if json.loads(row)["cksum"] != item["checksum"]:
            raise ValueError("unexpected dependency checksum")
        with path.open("ab") as output:
            output.write(row + b"\n")
        file = f"{name}-{v}.crate"
        cached = home/"cache"/CACHE/file
        if cached.exists():
            (reg/file).symlink_to(cached)


def resolve(version, packages, compile=False):
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        reg = root/"registry"
        external(reg)
        for name, (digest, frame) in packages.items():
            path = index(reg/"index", name)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(json.dumps(record(digest, frame))+"\n")
            (reg/f"{name}-{version}.crate").write_bytes(decode(frame)[1])
        (root/".cargo").mkdir()
        (root/".cargo/config.toml").write_text(
            '[source.crates-io]\nreplace-with="staged"\n[source.staged]\nlocal-registry="registry"\n')
        (root/"Cargo.toml").write_text(
            '[package]\nname="consumer"\nversion="0.0.0"\nedition="2024"\n[dependencies]\n'
            f'ferris-auth={{version="={version}",features=["sea-orm"]}}\n')
        (root/"src").mkdir()
        (root/"src/main.rs").write_text('fn main(){let _ = ferris_auth::Builder::default();}')
        env = {k: os.environ[k] for k in ("PATH", "HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN",
               "CARGO_BUILD_JOBS", "CARGO_PROFILE_DEV_DEBUG") if k in os.environ}
        env["CARGO_HOME"] = str(root/"home")
        subprocess.run(["cargo", "metadata", "--offline", "--format-version=1",
                        "--filter-platform", "x86_64-unknown-linux-gnu"],
                       cwd=root, stdout=subprocess.DEVNULL, env=env, check=True)
        lock = tomllib.loads((root/"Cargo.lock").read_text())
        found = {p["name"]: (p["source"], p["version"], p["checksum"])
                 for p in lock["package"] if p["name"] in NAMES}
        if found != {k: (SOURCE, version, v[0]) for k, v in packages.items()}:
            raise ValueError("consumer graph mismatch")
        if compile:
            subprocess.run(["cargo", "check", "--frozen"], cwd=root, env=env, check=True)
        print("Consumer verified seven exact crates.io archives")
