# Ferris Auth prereleases

## Install

Open [GitHub Releases](https://github.com/ferris-auth/ferris-auth/releases).
Find the newest published Ferris Auth prerelease, including the numeric
Rust suffix. Check its [implementation limits](README.md) and confirm the
same version appears in [crates.io versions](https://crates.io/crates/ferris-auth/versions).

Copy the exact `cargo add` command from the prerelease notes. Alternatively,
set `FERRIS_VERSION` to that full version without its leading `v`, then run

```sh
cargo add "ferris-auth@=${FERRIS_VERSION:?set FERRIS_VERSION to a published version}"
```

Import `ferris_auth`. Use `--features sea-orm` to enable the adapter.
Commit the lockfile after checking all seven package sources and hashes.
The Rust suffix is a numeric prerelease within the upstream version.
Each new upstream series starts at `-rust.1`. This port is incomplete.

Existing `1.7.32-rust.8` builds still need their original registry and lock.
Keep this configuration for those builds only.

```toml
[registries.ferris-auth]
index = "sparse+https://privatedevelopment.xyz/api/packages/ferris-auth/cargo/"
```

## Release checks

The [workflow](../.github/workflows/release.yml) runs on the original
repository's main branch. Run `dry-run` for a plan or `smoke` for an
additional read-only GitHub App check. Both resolve a fresh consumer from
seven staged archives, compile it offline and print the archive hashes.
Neither uploads packages or creates a tag. CI tests the locked workspace
on direct libSQL, SeaORM and PostgreSQL. Pull requests have no release job.

Only a protected main revision with a verified signature and a successful
push run of the exact CI workflow can publish. Keep main stationary while
publishing. Check the full revision, package notices and all seven hashes.
No ordinary workspace manifest enables direct publication.

## First publication

1. Configure the `crates-io` environment for main only. Bind the
   [release App](https://docs.github.com/en/actions/how-tos/secure-your-work/security-harden-deployments/workload-federation-in-github-apps)
   to `release.yml` for push and manual dispatch. Set the public client ID
   as `FERRIS_RELEASE_CLIENT_ID`. Run smoke before granting publication.
2. After explicit owner approval and email verification, place a short-lived
   publish-new-only token directly in the environment secret
   `CARGO_BOOTSTRAP_TOKEN`. Set the repository variable `FERRIS_RELEASES`
   to `bootstrap`. Dispatch `bootstrap` with the full approved main SHA.
   Only this manual step can upload the initial seven names at
   `1.7.32-rust.9`. A crate upload is irreversible.
3. Verify published hashes, the tag, App author and prerelease. Revoke and
   remove the bootstrap token. Configure each crate's
   [trusted publisher](https://github.com/rust-lang/crates-io-auth-action)
   for this repository, `release.yml`, environment `crates-io`.
4. Set `FERRIS_RELEASES` to `github` to enable subsequent package changes
   on main and manual `publish` with an exact SHA. These use temporary
   crates.io OIDC credentials. Leave the variable unset to block writes.

## Recovery

The publisher rechecks main before each upload, honors explicit rate limits
and verifies the public sparse index and downloaded bytes. Matching packages
survive a retry. Stop on missing or inconsistent data. After an uncertain
response check the public registry and wait for propagation before repeating
the same dispatch at the same revision. Never replace a package or move a tag.
The App creates the tag and prerelease only after all seven packages verify.
