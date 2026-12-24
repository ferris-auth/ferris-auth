# Dependency review

The [upstream watch](../.github/workflows/upstream.yml) checks the official
Better Auth releases at 00:17, 06:17, 12:17 and 18:17 UTC. Each stable core
version above the Cargo workspace baseline gets a separate review. Drafts,
prereleases, plugin tags and older versions are excluded. A scan without
the baseline at GitHub's 1,000-result limit fails for review. When the
anonymous API returns 403 or 429, check the public release listing from
page one. Require matching repository, headers and release index, and
stop without opening tickets unless the baseline appears within ten pages.

The [daily review](../.github/workflows/dependency-watch.yml) at 02:07 UTC
groups new public dependency updates. The same marker follows each version
across both trackers. No job assigns reviewers, mentions people, upgrades
code or grants publishing rights.

## Switch the issue writer

1. Keep the current Gitea writer during initial verification. On GitHub run
   each workflow from main with `dry-run`. Check the runner can read both
   public histories, including closed issues.
2. After verification retire the two Gitea schedules. Wait for any
   outstanding issue writes to finish. Only then set the GitHub repository
   variable `FERRIS_WATCHERS` to `github`. This enables scheduled runs and
   manual `create` from the original repository's main branch.
3. Use one issue writer. To reverse the handoff, first disable the GitHub
   writer and reconcile any GitHub-only markers before resuming Gitea.

GitHub writes use the current repository's temporary issue token. Gitea
history and all public dependency feeds are read anonymously. Each watcher
serializes manual and scheduled runs and checks both trackers twice before
posting. Keep the hidden marker when editing or closing an issue.
Pull requests do not count. After an interrupted post, inspect the tracker
before rerunning. A missing or unstable issue history blocks posting.
