"""Manual one-time copy of the original seven release archives. No rebuilds."""
from hashlib import sha256
import http.client
import json
import os

from crate_meta import bundle
from crate_registry import upload, DL
from crate_stage import NAMES, API
from patch_gate import MAIN, REPO, SERVER
from release_policy import publisher

VERSION = "1.7.32-rust.8"
TARGET = "f2ea5005f9afe1fc83480452758e74ba8b696c03"
BODY = "9b29e077dcc7debf8e77778b90fe2fbf83e896cb9c4aeffddfb26d5eac5b6ada"
OLD = "/api/packages/privatedevelopment/cargo"
PATH = "/api/v1/repos/" + REPO


def get(path):
    c = http.client.HTTPSConnection("privatedevelopment.xyz", timeout=25)
    try:
        c.request("GET", path)
        r = c.getresponse()
        if r.status != 200:
            raise ValueError("public source request failed " + str(r.status))
        return r.read()
    finally:
        c.close()


def guard():
    env = os.environ
    if (env["GITHUB_REF"] != MAIN or env["GITHUB_REPOSITORY"] != REPO
            or env["GITHUB_EVENT_NAME"] != "workflow_dispatch"
            or env["GITHUB_SERVER_URL"].rstrip("/") != SERVER
            or API != "https://privatedevelopment.xyz/api/packages/ferris-auth/cargo"):
        raise ValueError("unexpected workflow")
    repo = json.loads(get(PATH))
    if (repo["id"] != 11 or repo["full_name"] != "ferris-auth/ferris-auth"
            or repo["private"] is not False or repo["owner"]["id"] != 10
            or repo["owner"]["login"] != "ferris-auth"
            or json.loads(get(PATH+"/branches/main"))["commit"]["id"] != env["GITHUB_SHA"]):
        raise ValueError("wrong repository or stale run")


def collect():
    release = json.loads(get(PATH+"/releases/tags/v"+VERSION))
    body = release["body"]
    if (release["id"] != 18 or release["tag_name"] != "v"+VERSION
            or release["target_commitish"] != TARGET or not release["prerelease"]
            or release["draft"] or sha256(body.encode()).hexdigest() != BODY):
        raise ValueError("unexpected release")
    archives = {}
    for name in NAMES:
        filename = f"{name}-{VERSION}.crate"
        data = get(f"{OLD}{DL}/{name}/{VERSION}/download")
        if f"{sha256(data).hexdigest()}  {filename}" not in body.splitlines():
            raise ValueError("archive mismatch")
        archives[filename] = data
    prepared = bundle(VERSION, archives)
    for name, (row, _) in prepared.items():
        if [json.loads(line) for line in get(OLD+"/fe/rr/"+name).splitlines()] != [row]:
            raise ValueError("source index mismatch")
    return prepared


if __name__ == "__main__":
    key = os.environ.pop("CARGO_REGISTRY_PUBLISHER")
    guard()
    publisher(key)
    packages = collect()
    guard()
    upload(key, VERSION, packages)
