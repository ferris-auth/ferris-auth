"""Order stable upstream bases and their immutable Rust reservations."""
import re
import tomllib
from pathlib import Path

LEGACY = "1.7.31"


def numeric(base):
    if not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", base):
        raise ValueError("expected stable workspace version")
    return tuple(map(int, base.split(".")))


BASE = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["version"]
PREFIX = f"v{BASE}-rust."


def parts(tag):
    base, sep, number = tag[1:].partition("-rust.")
    if (not tag.startswith("v") or not sep or not re.fullmatch("[1-9][0-9]*", number)
            or not numeric(LEGACY) <= numeric(base) <= numeric(BASE)):
        raise ValueError("invalid or newer release tag")
    return base, int(number)


def order(tag):
    base, number = parts(tag)
    return numeric(base), number


def validate(tags):
    if len(set(tags.values())) != len(tags):
        raise ValueError("duplicate patch targets")
    previous = {LEGACY: 1}  # v1.7.31+rust.1 predates the registry
    for tag in sorted(tags, key=order):
        base, number = parts(tag)
        if number != previous.get(base, 0) + 1:
            raise ValueError("patch sequence gap")
        previous[base] = number


def plan(tags, sha):
    if numeric(BASE) < numeric(LEGACY):
        raise ValueError("unsupported upstream version")
    builds = {}
    for tag, target in tags.items():
        if tag.startswith(PREFIX):
            builds[parts(tag)[1]] = target
        elif target == sha:
            raise ValueError("cannot promote a previous upstream target")
    if len(set(builds.values())) != len(builds):
        raise ValueError("duplicate patch targets")
    for number, target in builds.items():
        if sha == target:
            return PREFIX + str(number)
    return PREFIX + str(max(builds, default=int(BASE == LEGACY)) + 1)
