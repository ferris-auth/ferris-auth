"""Keep credential handling in the independently built plugin."""
from pathlib import Path
import tomllib

root = Path("packages/passkey")
manifest = tomllib.loads((root / "Cargo.toml").read_text())
for section in ("dependencies", "dev-dependencies", "build-dependencies"):
    for name, options in manifest.get(section, {}).items():
        if isinstance(options, dict) and "path" in options:
            assert options == {"package": "ferris-auth-core", "path": "../core"}, name

def implementation(directory):
    return "\n".join(p.read_text() for p in directory.rglob("*.rs")
                     if "tests" not in p.parts and p.name != "tests.rs")

plugin = implementation(root / "src")
facade = implementation(Path("packages/ferris-auth/src"))
for phase in ("start", "finish"):
    for action in ("registration", "authentication"):
        method = f".{phase}_passkey_{action}("
        assert method in plugin and method not in facade, method
for endpoint in ("login", "register", "finish", "revoke", "list-user-passkeys",
                 "delete-passkey", "update-passkey"):
    assert f'route("/passkey/{endpoint}"' in plugin, endpoint
for forbidden in ("include!(", "#[path", "libsql::", "sea_orm::", "ferris_auth::"):
    assert forbidden not in plugin, forbidden
assert "auth_passkey::routes::<Auth>(auth.managed.is_some())" in facade
assert (root / "tests/plugin.rs").is_file()
print("Passkey plugin boundary verified")
