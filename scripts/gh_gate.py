"""Validate event identity, tag progression and a successful push check."""
import re
import time
from gh_stage import REPO
from patch_gate import MAIN, changes
from release_policy import ANCHORS
from release_sequence import plan, validate, order

ANCHOR = "v1.7.32-rust.8"
ORIGINAL = "f2ea5005f9afe1fc83480452758e74ba8b696c03"


def policy(env, sha, event):
    if (env.get("GITHUB_REPOSITORY") != REPO
            or env.get("GITHUB_REPOSITORY_ID") != "1510247397"
            or env.get("GITHUB_REPOSITORY_OWNER_ID") != "373191299"
            or env.get("GITHUB_SERVER_URL") != "https://github.com"
            or env.get("GITHUB_REF") != MAIN or env.get("GITHUB_SHA") != sha
            or not re.fullmatch("[a-f0-9]{40}", sha)):
        raise ValueError("wrong repository, branch or SHA")
    mode = env.get("MODE")
    name = env.get("GITHUB_EVENT_NAME")
    if name == "workflow_dispatch" and mode in ("dry-run", "smoke"):
        return mode
    writer = "bootstrap" if mode == "bootstrap" else "github"
    if env.get("WRITER") != writer or env.get("GITHUB_REF_PROTECTED") != "true":
        raise ValueError("publication disabled")
    if name == "workflow_dispatch":
        if mode not in ("bootstrap", "publish") or env.get("CONFIRM") != sha:
            raise ValueError("confirm the exact main commit")
        return mode
    if (name == "push" and not mode and event["ref"] == MAIN and event["after"] == sha
            and not event["forced"] and not event["deleted"]):
        return "auto"
    raise ValueError("unexpected trigger")


def good(run, sha):
    return (run["path"] == ".github/workflows/ci.yml" and run["event"] == "push"
            and run["head_repository"]["id"] == 1510247397 and run["head_branch"] == "main"
            and run["head_sha"] == sha and run["conclusion"] == "success")


def decide(tags, sha, mode, git):
    if any(tags.get(t) != v for t, v in {**ANCHORS, ANCHOR: ORIGINAL}.items()):
        raise ValueError("missing or changed historical tag")
    validate(tags)
    tag = plan(tags, sha)
    if order(tag) <= order(ANCHOR):
        raise ValueError("historical revision")
    latest = max(tags, key=order)
    if tag in tags and tag != latest:
        raise ValueError("obsolete revision")
    if mode == "bootstrap" and tag != "v1.7.32-rust.9":
        raise ValueError("not the first crates.io release")
    if mode == "auto" and (tag == "v1.7.32-rust.9" or tag in tags
                           or not changes(tags[latest], sha, git)):
        return None
    return tag


def eligible(get, sha, wait=False):
    obj = get("/commits/main")
    if obj["sha"] != sha or obj["commit"]["verification"]["verified"] is not True:
        raise ValueError("unsigned or stale main revision")
    for n in range(141):
        runs = get("/actions/workflows/ci.yml/runs?event=push&head_sha=" + sha)
        rows = [r for r in runs["workflow_runs"] if r["head_branch"] == "main"]
        if rows and good(rows[0], sha):
            return
        if not wait or (rows and rows[0]["conclusion"] is not None) or (not rows and n > 8):
            break
        time.sleep(20)
    raise ValueError("missing successful push build at this revision")
