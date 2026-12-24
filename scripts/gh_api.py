"""Fixed-origin requests. Only the release app can reserve a tag and release."""
from http.client import HTTPSConnection
import json
from gh_stage import REPO, URL
from release_sequence import BASE


def request(token, path, body=None):
    if not token or (body is not None and path not in ("/git/refs", "/releases")):
        raise ValueError("unexpected release request")
    headers = {"Accept": "application/vnd.github+json", "User-Agent": "Ferris-Auth-Release",
               "Authorization": "Bearer " + token, "Content-Type": "application/json"}
    c = HTTPSConnection("api.github.com", timeout=30)
    try:
        data = None if body is None else json.dumps(body)
        url = path if path == "/installation/repositories?per_page=2" else "/repos/" + REPO + path
        c.request("GET" if data is None else "POST", url, data, headers)
        reply = c.getresponse()
        if reply.status == 404 and data is None and path.startswith(("/git/ref/", "/releases/tags/")):
            return None
        if reply.status != (200 if data is None else 201):
            raise RuntimeError(f"GitHub release API HTTP {reply.status}")
        return json.loads(reply.read(4 * 1024 * 1024))
    finally:
        c.close()


def reserve(call, tag, sha):
    name = "refs/tags/" + tag
    path = "/git/ref/tags/" + tag
    if call(path) is None:
        call("/git/refs", dict(ref=name, sha=sha))
    row = call(path)
    if (row["ref"] != name or row["object"]["type"] != "commit"
            or row["object"]["sha"] != sha):
        raise ValueError("tag conflict")


def notes(tag, sha, packages):
    version = tag[1:]
    hashes = "\n".join(f"{d}  {n}-{version}.crate" for n, (d, _) in packages.items())
    return (f"Upstream base {BASE}\n\nRust revision {sha}\n\n"
            f"Partial port. [Features and limitations]({URL}/tree/{sha}/docs).\n\n"
            f"`cargo add ferris-auth@={version}`\n\nSHA256\n\n```\n{hashes}\n```")


def release(call, tag, sha, body):
    wanted = dict(tag_name=tag, name=tag, target_commitish=sha, body=body,
                  prerelease=True, draft=False)
    path = "/releases/tags/" + tag
    row = call(path)
    if row is None:
        call("/releases", wanted)
        row = call(path)
    if (any(row.get(k) != value for k, value in wanted.items())
            or row["author"]["login"] != "ferris-release[bot]"):
        raise ValueError("release conflict")
    print("Verified", URL + "/releases/tag/" + tag)


def previous(call, tag, sha):
    row = call("/releases/tags/" + tag)
    if (not row or row.get("tag_name") != tag or row["target_commitish"] != sha
            or row["draft"] or not row["prerelease"]
            or row["author"]["login"] != "ferris-release[bot]"
            or f"Rust revision {sha}\n" not in row["body"]):
        raise ValueError("finish the previous reservation before continuing")
