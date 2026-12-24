"""Use only a read-scoped installation token, after the offline archive plan."""
import os
from gh_api import request
from gh_stage import REPO


def verify(env, get):
    if (env.get("APP_SLUG") != "ferris-release" or env.get("MODE") != "smoke"
            or env.get("GITHUB_EVENT_NAME") != "workflow_dispatch"
            or env.get("GITHUB_REPOSITORY") != REPO
            or env.get("GITHUB_REF") != "refs/heads/main"):
        raise ValueError("unexpected identity or event")
    repos = get("/installation/repositories?per_page=2")
    repo, = repos["repositories"]
    if (repos["total_count"] != 1 or repo["id"] != 1510247397
            or repo["owner"]["id"] != 373191299 or repo["full_name"] != REPO):
        raise ValueError("unexpected installation scope")
    ref = get("/git/ref/heads/main")
    if ref["object"]["type"] != "commit" or ref["object"]["sha"] != env["GITHUB_SHA"]:
        raise ValueError("stale checkout")
    print("Read-only app check passed at", env["GITHUB_SHA"])


if __name__ == "__main__":
    token = os.environ.pop("APP_READ")
    verify(os.environ, lambda path: request(token, path))
