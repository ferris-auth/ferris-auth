"""Use the same repository's job token only for its private release."""
import http.client
import json
import os
from urllib.parse import quote, urlsplit


def request(path, body=None):
    base = urlsplit(os.environ["GITHUB_SERVER_URL"])
    if base.scheme != "https" or base.path.strip("/"):
        raise ValueError("expected HTTPS server root")
    conn = http.client.HTTPSConnection(base.hostname, base.port, timeout=25)
    repo = os.environ["GITHUB_REPOSITORY"]
    headers = {"Authorization": "token " + os.environ["JOB_TOKEN"],
               "Content-Type": "application/json"}
    try:
        conn.request("POST" if body else "GET", "/api/v1/repos/" + repo + path,
                     json.dumps(body) if body else None, headers)
        res = conn.getresponse()
        if res.status in (200, 201):
            return json.load(res)
        if res.status != 404 or body:
            raise RuntimeError(f"Gitea returned {res.status}")
    finally:
        conn.close()


def release(tag, sha, base):
    data = {"tag_name": tag, "name": tag, "prerelease": True, "draft": False,
            "target_commitish": sha,
            "body": f"Upstream base {base}\n\nRust revision {sha}\n\n"
                    "Partial port. See docs/v1.7.31.md at this revision for limitations."}
    path = "/releases/tags/" + quote(tag, safe="")
    if request(path) is None:
        request("/releases", data)
    actual = request(path)
    if not actual or any(actual.get(k) != v for k, v in data.items()):
        raise ValueError("release differs from expected metadata")
    print("Verified pre-release", tag, sha)
