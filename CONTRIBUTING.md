# Contributing to Ferris Auth

Ferris Auth is an independent Rust port of selected Better Auth behavior.
Check [scope and limits](docs/README.md) and [progress](PROGRESS.md).
Describe the behavior you tested, the upstream version and any remaining
differences. An endpoint or schema alone does not establish parity.

## Submit a change

* External contributors can fork the GitHub repository and open a pull
  request there. Fork pull requests stay on GitHub. Their checks run with
  read-only repository access and no publishing credentials.
* Maintainers share signed branch history between Gitea and GitHub. Start
  a topic branch at the current shared revision. Push to one host and
  verify the matching commit on the other before continuing. Coordinate
  workflow updates with maintainers. Stop on divergent history and avoid
  force pushes. Never move a published tag.
* Sign every commit with a trusted key. Follow [contributor rules](AGENTS.md)
  for commits and pull request, merge and squash titles. Use a lowercase
  type and scope followed by a short imperative summary, for example
  `fix(session): reject an expired session`.
* Keep handwritten source files below 4,000 bytes. Include a focused
  regression test and exercise relevant storage backends with synthetic
  data. Run `cargo test --workspace --locked` and
  `python3 -B -m unittest discover -s scripts`. Check the
  [CI script](scripts/github/test.sh) for additional feature combinations.

## Report a problem

Search existing issues first. Include the revision, feature flags, storage
backend, expected behavior, actual behavior and a small reproduction using
invented data. Keep private keys, tokens, credentials and personal records
out of issues and logs. Report sensitive security findings privately to
maintainers instead of opening a public reproduction.
