# Better Auth release watch

Gitea checks the official better-auth/better-auth GitHub releases at minute
17 of 00, 06, 12 and 18 UTC. Each stable core tag above the upstream version
in the workspace Cargo.toml gets a separate review issue mentioning
@muncherelli. Drafts, prereleases, plugin tags and older versions are excluded.

Use **Actions → Better Auth upstream releases → Run Workflow** on main.
Leave `dry-run` to preview or enter `create` to open missing reviews.
There is no version input. The job cannot release packages or upgrade code.

GitHub receives anonymous requests. The scan stops after the page containing the baseline or at GitHub's
1,000-result limit. If pagination reaches that limit without the baseline,
the run fails for review. Only validated numeric versions pass to the
Gitea issue step. Its temporary job token is restricted to contents read
and issues write in this repository.

Scheduled and manual runs share a concurrency group. Before each post, the
watch scans open and closed issues for the version marker or original title.
Keep the HTML marker when editing or closing an issue. Pull requests do not
count. After an interrupted post, rerun the workflow. Previously created
reviews are skipped even when closed.
