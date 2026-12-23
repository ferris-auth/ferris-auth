# Private Rust prereleases

The source workspace stays at 1.7.31 with publication disabled. Keep
v1.7.31 and v1.7.31+rust.1 unchanged. Registry versions start at
1.7.31-rust.2 and use numeric prerelease ordering. Tags prefix v.

Configure Cargo with registry privatedevelopment at
`sparse+https://privatedevelopment.xyz/api/packages/privatedevelopment/cargo/`
and credential-provider `cargo:token`. Pin each direct dependency to
`=1.7.31-rust.3` or the exact desired published version. Provide the
reader secret prefixed by `Bearer ` only during authenticated fetch.
Build offline with the locked graph after removing credentials.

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

## Registry permissions

The test job reads contents. Only the publisher requests contents write via
the temporary job token for tags and releases. Restricted passwordless bots
have package access across privatedevelopment, with no repositories assigned
and no repository creation or admin rights.

- better-auth-rust-bot (Better Auth Rust Bot) in cargo-publishers uses write:package via
  CARGO_REGISTRY_PUBLISHER in privatedevelopment/better-auth-rust.
- odb-crate-reader-bot in cargo-readers uses read:package via
  CARGO_REGISTRY_READER in privatehosting/odb.

Keep keys in the respective Gitea Actions secrets and out of tests. An offline
container packages the reserved revision with staged manifests, exact private
dependencies and no library lockfiles. Both MIT notices must match the root copies.
A reviewed PUBLIC_READS change is required for public access. The job
checks index records and downloads before releasing SHA256 hashes.
Run `python3 -B scripts/crate_check.py` with cached Linux dependencies
to check resolution locally.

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
  and repairs packages and notes for that existing tag. It never creates
  a new historical tag. Then rerun the pending newer publication if needed.

## Ordering and recovery

The publisher verifies the prior release before reserving another number.
Docs and CI advances preserve the tested SHA. A newer code push supersedes
a stale unreserved build. Check the newer run. Retry when refs change or
competing runs reserve the same number. Stop on conflicting metadata, hashes,
duplicate targets, invalid suffixes or gaps. Never move or delete a tag.
