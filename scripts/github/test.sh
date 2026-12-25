#!/usr/bin/env bash
# Run only on a disposable GitHub-hosted runner. No credentials enter Docker.
set -euo pipefail
image=rust:1.94.0-trixie
floor=$(python3 -IB -c 'import tomllib; print(tomllib.load(open("Cargo.toml","rb"))["workspace"]["package"]["rust-version"])')
[[ "$image" == "rust:$floor-trixie" ]]
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
git archive HEAD | tar -x -C "$root"
run() {
  docker run --rm --user "$(id -u):$(id -g)" --cap-drop=ALL \
    --security-opt=no-new-privileges -v "$root:/work" -w /work \
    -e HOME=/work -e CARGO_HOME=/work/.cache -e CARGO_BUILD_JOBS=2 \
    -e CARGO_PROFILE_TEST_DEBUG=0 -e CARGO_PROFILE_DEV_DEBUG=0 \
    -e CARGO_INCREMENTAL=0 "$@"
}
run "$image" cargo fetch --locked
compiler=$(run --network=none "$image" rustc --version)
echo "$compiler"
[[ "$compiler" == "rustc $floor "* ]]
run --network=none "$image" sh -eu -c '
  cargo test --frozen --workspace --all-targets
  cargo run --frozen --example quickstart
  cargo test --frozen --workspace --all-targets --features ferris-auth/sea-orm
  cargo run --frozen -p ferris-auth-sea-orm-adapter --example dialects
  cargo test --frozen --workspace --all-targets --features ferris-auth/postgres
'
