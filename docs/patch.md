# Private Rust prereleases

The workspace remains unpublished at upstream version 1.7.31. Gitea assigns
v1.7.31+rust.N to tested snapshots. The integer N orders these builds. Cargo
ignores build metadata when comparing versions, so pin consumers to the full
Git commit. The original v1.7.31 tag stays unchanged.

## Automatic publication

Pushes to main affecting packages/**, Cargo.toml or Cargo.lock trigger Rust
patch. The workflow checks the complete before/after diff, including renames.
Markdown and reStructuredText guides alone do not publish. Other branches,
tags and release events cannot start an automatic release. Changes to the
workflow and scripts alone should be tested with a manual dry run.

Tests check the private workspace, file sizes, release logic and commit subjects.
A disposable rust:1.100.1-trixie container runs the locked workspace and all
targets on both the default direct libSQL path and the sea-orm feature path.
It also runs quickstart and the dialects example. Only a successful test run
can start publication. The guest enforces verified Git commits. The release
itself uses an unsigned lightweight tag and private prerelease notes, with no
artifact signing, application deployment or crates.io publication.

The test job reads contents. Only the publish job requests contents write with
the temporary same-repository Gitea job token. Do not add a PAT. The runner
needs Python 3.11+, Git, Docker, checkout access and the locked dependencies.

## Manual testing and retry

- Fetch all tags and run `python3 -B scripts/patch.py` in a clean checkout for
  a local preview. Run `python3 -B -m unittest discover -s scripts` for tests.
- In Gitea Actions select Rust patch on main. Leave confirm as `dry-run` and
  retry blank to run tests without a release.
- To publish tested main manually, enter the current full main SHA in confirm.
  Identical code to the latest patch does not consume a new number. An existing
  reservation for this SHA is reused and verified.
- If a tag exists without its release and main has advanced, review the
  original run and tag target first. Enter the current main SHA in confirm
  and the already reserved ancestor SHA in retry. This tests current main
  and repairs only the release notes for that existing tag. It never creates
  a new historical tag. Then rerun the pending newer publication if needed.

## Ordering and recovery

The publisher reads live refs and verifies the previous prerelease before
reserving another number. If main advanced only in documentation or CI, the
tested code SHA still gets its release. If newer code supersedes it before
reservation, the stale run stops. Check the newer run. A changed ref snapshot
or competing reservation may require a retry. A concurrent identical release
must match the tag, target, title, notes, draft and prerelease flags.

A tag push and release creation are separate operations. After interruption,
compare the remote lightweight tag SHA and Gitea release with the reviewed
revision. Rerun as above. Stop for conflicting metadata, duplicate targets,
invalid suffixes or gaps. Never force, delete or move a release tag. This
workflow enforces that policy in the publisher without changing server tag
permissions.
