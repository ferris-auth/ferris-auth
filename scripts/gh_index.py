"""Cross-check Cargo publish metadata and sparse-index dependency aliases."""
import json
import struct
from gh_stage import NAMES


def decode(frame):
    n, = struct.unpack("<I", frame[:4])
    return json.loads(frame[4:n+4]), frame[n+8:]


def record(digest, frame):
    meta, _ = decode(frame)
    deps = []
    for d in meta["deps"]:
        dep = dict(name=d["explicit_name_in_toml"] or d["name"], req=d["version_req"],
                   registry=None, target=d["target"], features=d["features"],
                   kind=d["kind"], optional=d["optional"],
                   default_features=d["default_features"])
        if d["explicit_name_in_toml"]:
            dep["package"] = d["name"]
        deps.append(dep)
    return dict(name=meta["name"], vers=meta["vers"], cksum=digest, deps=deps,
                rust_version=meta["rust_version"], yanked=False, features={}, features2=meta["features"], v=2)


def aliases(row):
    result = []
    for dep in row["deps"]:
        actual = dep.get("package") or dep["name"]
        if dep.get("registry") or dep["name"] in NAMES and dep["name"] != actual:
            raise ValueError("unexpected registry or alias")
        if actual in NAMES:
            result.append((actual, dep["name"], dep["req"], dep["kind"], dep["optional"],
                           dep["default_features"], sorted(dep["features"]), dep.get("target")))
    return sorted(result)
