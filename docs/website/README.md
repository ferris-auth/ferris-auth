# Ferris Auth website

Run from this directory in a clean Git checkout with Python 3.11 or newer.
Use a fresh output directory for each build. Move an earlier `dist/` aside first.

```sh
python3 -B tools/build.py
python3 -B tools/check.py
python3 -m http.server --bind 127.0.0.1 --directory dist
```

Serve at the site root. The generator reads the reviewed Markdown guides and both
licenses from this checkout. Each input must match the reviewed manifest in
`docs/site/approved.txt`. Keep the allowlist and markup rules narrow when
adding content. The templates, styles, interactive Ferris artwork and search
run without external scripts, analytics or a package manager.

The current install command lets Cargo select a published registry version. A release
must have a full revision and matching lightweight tag. Use the release for
the quickstart and the main revision for guide source links.

## Release archives

The docs menu keeps current guides under `/docs/` and renders published
release editions under versioned paths. Each archive reads only reviewed
Markdown and license files from the release's pinned Git commit. The current
renderer supplies the interface, and each archive has its own search index.
If a release lacks a particular guide, the menu links to that edition's index.

GitHub archives start with v1.7.32-rust.9. Each public release requires the
Ferris release bot and a tag pointing to its recorded commit. The v1.7.32-rust.8
entry is pinned separately to its original Gitea release. Earlier Better Auth
Rust tags are outside the Ferris archive. The .8 setup retains the original
distribution instructions. GitHub archive setup pages show their actual
published crate versions. A shallow checkout fetches any
missing verified Git objects without running code from those revisions.

The publisher workflow lives in the ferris-auth.github.io repository. It
requires a verified library main commit with successful push CI at that exact
revision. It builds without repository permissions, then deploys only the
checked static artifact. On scheduled checks it compares `release.json`
with the published site so a change to either main or the release refreshes
the site. A manual run can republish the same content.
