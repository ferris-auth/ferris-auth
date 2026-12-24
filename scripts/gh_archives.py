"""Create exact Cargo API frames from checked, reproducible Cargo archives."""
from hashlib import sha256
import io
import json
from pathlib import Path
import struct
import tarfile
import tomllib

from gh_stage import MSRV, NAMES, URL


def frame(data):
    return struct.pack("<I", len(data)) + data


def dependency(name, version, alias, spec, kind):
    actual = spec.get("package", alias)
    if set(spec) - {"package", "version", "features", "optional", "default-features"}:
        raise ValueError("only crates.io dependencies allowed")
    if actual in NAMES:
        if spec["version"] != "=" + version or NAMES.index(actual) >= NAMES.index(name):
            raise ValueError("internal dependency pin or order")
    elif actual.startswith(("ferris-auth", "better-auth")):
        raise ValueError("unrecognized dependency")
    return dict(name=actual, version_req=spec["version"], kind=kind,
                explicit_name_in_toml=alias if alias != actual else None,
                optional=spec.get("optional", False), target=None, registry=None,
                features=spec.get("features", []),
                default_features=spec.get("default-features", True))


def prepare(name, version, data):
    prefix = f"{name}-{version}/"
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        files = archive.getnames()
        if (len(files) != len(set(files)) or any(not f.isfile() or
                not f.name.startswith(prefix) or ".." in Path(f.name).parts
                for f in archive)):
            raise ValueError("unexpected crate contents")
        for notice in ("LICENSE", "LICENSE-BETTER-AUTH.md"):
            if archive.extractfile(prefix + notice).read() != Path(notice).read_bytes():
                raise ValueError("license changed")
        manifest = tomllib.load(archive.extractfile(prefix + "Cargo.toml"))
        readme = archive.extractfile(prefix + "README.md").read().decode()
    p = manifest["package"]
    if (p["name"] != name or p["version"] != version or p["publish"] != ["crates-io"]
            or p.get("rust-version") != MSRV
            or "target" in manifest or p.get("links") or p["license"] != "MIT"
            or p["repository"] != URL or not p["description"]
            or f"cargo add ferris-auth@={version}" not in readme):
        raise ValueError("package identity or metadata")
    meta = dict(name=name, vers=version, rust_version=p["rust-version"], features=manifest.get("features", {}),
                deps=[], authors=p.get("authors", []), license=p["license"],
                repository=URL, description=p["description"], readme=readme,
                readme_file="README.md", categories=[], keywords=[], badges={})
    for kind in ("normal", "build", "dev"):
        group = "" if kind == "normal" else kind + "-"
        for alias, spec in manifest.get(group + "dependencies", {}).items():
            meta["deps"].append(dependency(name, version, alias, spec, kind))
    return sha256(data).hexdigest(), frame(json.dumps(meta).encode()) + frame(data)


def bundle(version, files):
    if set(files) != set(NAMES):
        raise ValueError("expected seven archives")
    return {n: prepare(n, version, files[n]) for n in NAMES}
