# Dependency review

GitHub Actions checks `main` daily at 02:07 UTC and on manual dispatch.
Preview locally with `python3 -I -B scripts/depwatch/run.py` on Python 3.11+.
Only the workflow writes issues using a temporary same-repository token.
Issues have no assignee or personal mentions. Repository subscriptions still apply.
Public feeds receive anonymous requests. No packages are installed or upgraded.

Keep the hidden dependency and version markers when editing or closing issues.
A second read before posting checks both open and closed issues. Runs share
a concurrency group. Inspect failed runs for unavailable feeds and rerun
after recovery. Partial results may already have an issue.

Update the checkout SHA mapping in `scripts/watch_config.py` with the workflow.

The scan covers direct public Cargo dependencies, npm reference plugins and CI tools. The [upstream watcher](upstream.md) handles Better Auth core separately.
