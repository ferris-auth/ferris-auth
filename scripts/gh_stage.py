"""Stage seven exact, public-only manifests from one committed tree."""
import io
import os
import re
import subprocess
import tarfile
import tomllib
from pathlib import Path
from tempfile import TemporaryDirectory

from release_sequence import BASE, parts

MSRV = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]["rust-version"]
REPO = "ferris-auth/ferris-auth"
URL = "https://github.com/" + REPO
NAMES = tuple("ferris-auth" + suffix for suffix in (
    "-core", "-api-key", "-sea-orm-adapter", "-oauth-provider", "-mcp", "-passkey", ""
))
TAGS = dict(zip(NAMES, ("Core types", "API keys", "SeaORM adapter", "OAuth provider",
                        "MCP support", "Passkeys", "Rust authentication toolkit")))


def stage(root, sha, version):
    if not re.fullmatch("[a-f0-9]{40}", sha) or parts("v" + version)[0] != BASE:
        raise ValueError("invalid release")
    data = subprocess.check_output(["git", "archive", sha, "Cargo.toml", "Cargo.lock",
                                    "packages", "LICENSE", "LICENSE-BETTER-AUTH.md"])
    with tarfile.open(fileobj=io.BytesIO(data)) as files:
        if any(not (x.isdir() or x.isfile()) for x in files):
            raise ValueError("unexpected source link")
        files.extractall(root, filter="data")
    cargo = root / "Cargo.toml"
    cargo.write_text(cargo.read_text().replace(f'"{BASE}"', f'"{version}"')
                     .replace("publish = false", 'publish = ["crates-io"]'))
    lock = root / "Cargo.lock"
    text, n = re.subn(r'(name = "ferris-auth[^"]*"\nversion = ")' + re.escape(BASE) + '"',
                      rf'\g<1>{version}"', lock.read_text())
    if n != 7:
        raise ValueError("workspace mismatch")
    lock.write_text(text)
    for manifest in root.glob("packages/*/Cargo.toml"):
        body = manifest.read_text()
        name = tomllib.loads(body)["package"]["name"]
        description = f"{TAGS[name]} for Ferris Auth, a partial Rust port of Better Auth"
        meta = f'description = "{description}"\nrepository = "{URL}"\nreadme = "README.md"'
        body = body.replace("[package]", "[package]\n" + meta)
        body = re.sub(r'\bpath\s*=\s*"\.\./', f'version = "={version}", path = "../', body)
        manifest.write_text(body)
        page = f"{URL}/tree/v{version}/docs"
        manifest.with_name("README.md").write_text(
            f"# {name}\n\n{description} targeting {BASE}. Prerelease. Requires Rust {MSRV} or later.\n\n"
            f"Use the facade with `cargo add ferris-auth@={version}`. "
            f"Review the [supported features and limitations]({page}) first.\n\n"
            "MIT. Includes attribution for Better Auth in LICENSE-BETTER-AUTH.md.\n")


def build(sha, version):
    with TemporaryDirectory() as directory:
        root = Path(directory)
        stage(root, sha, version)
        env = {k: v for k, v in os.environ.items() if k in
               ("PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "TMPDIR")}
        cargo = subprocess.check_output(["cargo", "--version"], text=True, env=env)
        if not cargo.startswith("cargo 1.100.1 "):
            raise ValueError("unexpected Cargo version")
        subprocess.run(["cargo", "package", "--frozen", "--workspace", "--no-verify",
                        "--exclude-lockfile", "--registry", "crates-io"], cwd=root,
                       env=env, check=True)
        files = {p.name: p.read_bytes() for p in root.glob("target/package/*.crate")}
        if set(files) != {f"{n}-{version}.crate" for n in NAMES}:
            raise ValueError("incorrect archive set")
        return {n: files[f"{n}-{version}.crate"] for n in NAMES}
