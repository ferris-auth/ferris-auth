"""Run from the repository root with Python 3.11+."""
from pathlib import Path
import tomllib

root = Path("packages")
expected = {"ferris-auth", "core", "api-key", "mcp", "oauth-provider", "passkey", "sea-orm-adapter"}
assert {p.name for p in root.iterdir() if p.is_dir()} == expected
assert "package" not in tomllib.loads(Path("Cargo.toml").read_text())
for name in expected:
    m = tomllib.loads((root/name/"Cargo.toml").read_text())
    for license in ('LICENSE', 'LICENSE-BETTER-AUTH.md'):
        assert (root/name/license).read_bytes() == Path(license).read_bytes()
    for key in ["version", "license", "publish"]:
        assert m["package"][key] == {"workspace": True}
    assert (root/name/"src/lib.rs").stat().st_size
for path in ["api/routes", "auth", "db", "cookies", "crypto", "plugins/username",
             "plugins/organization/routes", "plugins/admin", "plugins/two-factor","plugins/phone-number","plugins/last-login-method","plugins/jwt"]:
    assert any((root/"ferris-auth/src"/path).glob("*.rs")), path
assert any((root/"api-key/src/routes").glob("*.rs"))
for folder in [root, Path("test")]:
    for path in folder.rglob("*"):
        if "node_modules" in path.parts or path.suffix not in {
            ".rs", ".toml", ".sql", ".py", ".mjs", ".sh"
        }:
            continue
        assert path.stat().st_size < 4000, path
print("Workspace packages, source layout and sizes verified")
workspace = tomllib.loads(Path("Cargo.toml").read_text())["workspace"]["package"]
assert workspace["version"] == "1.7.32" and workspace["publish"] is False

import runpy
runpy.run_path("test/routing.py")
runpy.run_path("test/passkey.py")
