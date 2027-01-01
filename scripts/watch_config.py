from pathlib import Path
import re

REPO = "ferris-auth/ferris-auth"
BRANCH = "main"


def github(w, repo, pin, path, name=None):
    # Read only the official stable tag redirect. Never request its target.
    import http.client
    url = "https://github.com/" + repo + "/releases/latest"

    def load():
        conn = http.client.HTTPSConnection("github.com", timeout=20)
        try:
            conn.request("HEAD", "/" + repo + "/releases/latest",
                         headers={"User-Agent": "DependencyReview/1.0"})
            response = conn.getresponse()
            target = response.getheader("Location", "")
            prefix = "https://github.com/" + repo + "/releases/tag/"
            if response.status != 302 or not target.startswith(prefix):
                raise ValueError
            tag = target[len(prefix):].removeprefix("docker-").removeprefix("jq-")
            return [tag], url
        finally:
            conn.close()

    w.check("tool:" + (name or repo), pin, "stable", load, path)


ACTIONS = {
    'actions/checkout': ('3d3c42e5aac5ba805825da76410c181273ba90b1', '7.0.1'),
    'actions/create-github-app-token': ('acaece7d8da19e4b5d04e168913c70a76932682e', '3.5.0'),
    'actions/download-artifact': ('9000827ccba6bdab643e8b6fd33ac0654aef8333', '8.0.2'),
    'actions/setup-node': ('53b83947a5a98c8d113130e565377fae1a50d02f', '6.3.0'),
    'actions/upload-artifact': ('cf430e030ddbb5b0abf93d22962f4752f3646cd9', '7.0.2'),
    'rust-lang/crates-io-auth-action': ('3268eb413133e2960fa4ae0e963ca76380c54cd9', '1.0.6'),
    'SonarSource/sonarqube-scan-action': ('df8fcbf68e4d0aa897a60b23717c13dec6bfe079', '9.0.0'),
    'taiki-e/install-action': ('3e258e9f8bebcb4a8b78db183a4c155b8469827b', '2.91.15'),
}


def workflow_actions(w, path):
    for line in path.read_text().splitlines():
        entry = line.lstrip(" \t")
        if entry.startswith("-"):
            entry = entry[1:].lstrip(" \t")
        if not entry.startswith("uses:"):
            continue
        value = entry.removeprefix("uses:").strip()
        ref = value.split(maxsplit=1)[0] if value else ""
        if ref.startswith("./"):
            continue
        action, _, sha = ref.partition("@")
        pin = ACTIONS.get(action)
        if pin is None or sha != pin[0]:
            w.note("Review action pin")
            continue
        github(w, action, pin[1], str(path))


def collect(w):
    for path in sorted(Path(".github/workflows").glob("*.yml")):
        workflow_actions(w, path)

    for path in Path("packages").glob("*/Cargo.toml"):
        w.cargo(str(path), workspace="Cargo.toml")
    w.npm("test/reference/package.json", skip={"better-auth", "@better-auth/core"},
          public={"@better-auth/"+name for name in
                  ("utils", "api-key", "passkey", "oauth-provider", "mcp")})
    # The CI image is pinned to the minimum supported Rust, not a release toolchain.
    path = Path(".github/workflows/release.yml")
    pins = re.findall(r"^  RUSTUP_TOOLCHAIN: ['\"]([0-9]+\.[0-9]+\.[0-9]+)['\"]$", path.read_text(), re.M)
    if len(pins) != 1:
        w.note("Review publisher Rust pin")
    else:
        github(w, "rust-lang/rust", pins[0], str(path), "rust-publisher")
