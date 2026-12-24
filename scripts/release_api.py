"""Use the same repository's job token only for its release."""
import http.client
import json
import os
import re
from crate_stage import manifest_names, OLD_NAMES
from release_policy import ANCHORS
from urllib.parse import quote
from patch_gate import REPO, SERVER


def request(path, body=None):
    conn = http.client.HTTPSConnection(SERVER.removeprefix("https://"), timeout=25)
    repo = REPO
    headers = {"Authorization": "token " + os.environ["JOB_TOKEN"],
               "Content-Type": "application/json"}
    try:
        conn.request("POST" if body else "GET", "/api/v1/repos/" + repo + path,
                     json.dumps(body) if body else None, headers)
        res = conn.getresponse()
        if res.status in (200, 201):
            return json.load(res)
        if body and res.status == 409:
            return None  # Simultaneous POST. Verify the stored release below.
        if res.status != 404 or body:
            raise RuntimeError(f"Gitea returned {res.status}")
    finally:
        conn.close()


def release(tag, sha, base, *, create=True, checksums=None):
    doc = "v1.7.31.md" if base == "1.7.31" else "README.md"
    data = {"tag_name": tag, "name": tag, "prerelease": True, "draft": False,
            "target_commitish": sha,
            "body": f"Upstream base {base}\n\nRust revision {sha}\n\n"
                    f"Partial port. See docs/{doc} at this revision for limitations."}
    if checksums:
        data["body"] += "\n\nSHA256\n\n```\n" + checksums + "\n```"
    path = "/releases/tags/" + quote(tag, safe="")
    if create and request(path) is None:
        request("/releases", data)
    actual = request(path)
    if not create and actual:
        names = OLD_NAMES if tag in ANCHORS else manifest_names(tag[1:])
        lines = [r"[0-9a-f]{64}  " + re.escape(f"{n}-{tag[1:]}.crate") for n in names]
        pattern = re.escape(data['body']) + "\n\nSHA256\n\n```\n" + "\n".join(lines) + "\n```"
        if not re.fullmatch(pattern, actual['body']):
            raise ValueError("invalid prior checksum manifest")
        data['body'] = actual['body']
    if not actual or any(actual.get(k) != v for k, v in data.items()):
        raise ValueError("release differs from expected metadata")
    print("Verified pre-release", tag, sha)
