# Manual Rust builds

Keep Cargo at the upstream base 1.7.31. Fetch all tags and run
`python3 -B scripts/patch.py` from a clean checkout for a local preview.
Only the numeric suffix of v1.7.31+rust.N orders these builds. Pin consumers
to the actual Git revision. Cargo ignores build metadata for precedence.

In Gitea Actions select Rust patch and main. Leave dry-run for tests only.
To publish, dispatch again with the reviewed full main commit SHA.
The first patch is v1.7.31+rust.1. Each build remains a pre-release.
No normal push runs this workflow.

The runner needs Git, Python 3.11+, Docker, access to rust:1.100.1-trixie, dependencies
and checkout action access. Only the publish job requests same-repository
contents write via the temporary Gitea job token. Repository policy can
prevent tag creation or releases. Do not substitute a personal token.

The publisher rechecks main, uses a non-forced lightweight tag push and
verifies the target before posting release notes. Rerun the same revision
after an interrupted API call. A concurrent conflict fails safely and a
retry checks the existing release. If main advanced after tag reservation,
stop and review the existing tag manually. Never move it. Immutability here
is enforced by the command, not a change to server-side tag protections.
