# Ferris Auth prereleases

The first legacy registry release is `1.7.31-rust.3`. The seven
`1.7.31-rust.2` downloads were withdrawn because license notices were
incomplete. The Git tags, source history, release notes and original hashes
remain available. Use the numeric Rust prerelease suffix when comparing
versions. The workspace version identifies the stable upstream release.
Direct workspace publication stays disabled. Each newer upstream base
starts at `-rust.1` and advances independently to `-rust.2` and beyond.
Move legacy `better-auth` pins to `ferris-auth` and import `ferris_auth`.

## Install

Add this entry to your project's `.cargo/config.toml`.

```toml
[registries.privatedevelopment]
index = "sparse+https://privatedevelopment.xyz/api/packages/privatedevelopment/cargo/"
```

Add the dependency to your `Cargo.toml`.

```toml
[dependencies]
ferris-auth = { version = "=1.7.32-rust.8", registry = "privatedevelopment" }
```

Enable `features = ["sea-orm"]` for the optional adapter. Fetches are public
and require no registry token. Review and commit your lockfile. Fetch with
`cargo fetch --locked` and build offline with `cargo build --frozen`.
Check [port limitations](README.md) before using this prerelease.

## Automatic publication

Rust patch checks pushes to main affecting packages/**, Cargo.toml or
Cargo.lock. The complete diff includes renames. Documentation-only changes,
other branches, tags, releases and pull requests cannot publish. Review
workflow and publisher changes before merging into main.

The server enforces verified signed commits. Tests run in an isolated
Rust container with locked dependencies on the direct libSQL, PostgreSQL and
SeaORM paths. The publisher runs only after tests pass. It checks the
repository, owner and publisher identities and the package write scope.
Only the publisher job requests contents write through the temporary
job token. Keep the restricted `ferris-auth-bot` organization-wide package write
token in the repository's CARGO_REGISTRY_PUBLISHER secret.

Before reserving a number the publisher checks all previous series,
all historical tag targets through 1.7.32-rust.7 and the latest prerelease manifest, even
across an upstream change. Finish any pending reservation before bumping
the workspace. Never reuse a prior base or promote its source to a new
series. The publisher reserves a lightweight tag and packages its revision
offline. Each archive must include both MIT notices matching the root
copies. All internal dependencies use the same registry and exact version.
The job verifies authenticated and anonymous reads, index metadata and
downloaded SHA256 hashes before posting the Gitea prerelease. Tags and
release artifacts are unsigned.

## Testing and recovery

- Fetch tags and run `python3 -B scripts/patch.py` in a clean checkout
  for a local preview. Run `python3 -B -m unittest discover -s scripts`
  for release tests and `python3 -B scripts/crate_check.py` with cached
  Linux dependencies to check offline package resolution.
- Run Cargo access checks on main to verify publisher identity and scope
  with a read-only request. A separate anonymous step checks registry
  configuration, indexes and downloads against the Ferris Auth .8 baseline.
- In Rust patch on main, leave confirm as `dry-run` and retry blank to
  test without publishing. Enter the current full main SHA to publish.
  Unchanged package code does not consume another number.
- To repair a partial upload, confirm current main and supply the existing
  latest reservation SHA from the current series in retry. Check its tests first.
  Matching versions are reused. Conflicts, changed anchors and withdrawn
  versions stop publication. Never move a tag or replace an archive.
- If a newer code push supersedes a run, check the newer run. A docs-only
  advance leaves a tested code revision eligible. If two runs compete,
  check the existing reservation and retry the missing publication.
