"""Only repository-bound GitHub Actions jobs may write update tickets."""
import os
import re
from depwatch.collect import Watch
from depwatch.issues import group
from gh_issues import Issues
from patch_gate import REPO, MAIN
from upstream_issues import proposal
from upstream_releases import baseline, candidates
from watch_config import collect


def target(env):
    job, event = env["REVIEW"], env["GITHUB_EVENT_NAME"]
    if (env["GITHUB_SERVER_URL"] != "https://github.com"
            or env["GITHUB_REPOSITORY"] != REPO or env["GITHUB_REF"] != MAIN
            or env["GITHUB_REPOSITORY_ID"] != "1510247397"
            or env["GITHUB_REPOSITORY_OWNER_ID"] != "373191299"
            or job not in ("upstream", "dependencies")):
        raise ValueError("invalid environment")
    active = env.get("WRITER") == "github"
    mode = env.get("MODE")
    if event == "schedule" and active:
        return job, True
    if event == "workflow_dispatch" and mode in ("dry-run", "create"):
        if mode == "dry-run" or active:
            return job, mode == "create"
    raise ValueError("inactive or unknown trigger")


def once(client, draft):
    for _ in range(2):
        issue = draft(list(client.rows()))
        if not issue:
            return
        if not client.write:
            print("Would open:", issue["title"])
            return
    client.publish(issue)


def upstream(client, base, versions):
    for v in versions:
        issue, marker = proposal(base, v)

        def draft(rows):
            if not any(marker in body or title == issue["title"] for title, body in rows):
                return issue

        once(client, draft)


def digest(client, watch):
    def draft(rows):
        seen = {m for _, body in rows for m in re.findall(
            r"<!-- depwatch:v1:[0-9a-f]{64} -->", body)}
        return group(watch, seen)

    once(client, draft)


def main():
    name, write = target(os.environ)
    client = Issues(os.environ.pop("WATCH_TOKEN"), write)
    if name == "upstream":
        base = baseline()
        upstream(client, base, candidates(base))
    else:
        w = Watch()
        w.config_url = f"https://github.com/{REPO}/blob/main/scripts/watch_config.py"
        collect(w)
        print(len(w.cache), "feeds,", len(w.items), "updates,", len(w.notes), "warnings")
        if not w.cache:
            raise ValueError("no feeds")
        if w.items:
            digest(client, w)
        if w.notes:
            raise RuntimeError("partial scan, review the public feeds")


if __name__ == "__main__":
    main()
