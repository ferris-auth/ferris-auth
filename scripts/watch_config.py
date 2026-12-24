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


def collect(w):
    actions = {
        'actions/checkout': ('3d3c42e5aac5ba805825da76410c181273ba90b1', '7.0.1'),
        'actions/create-github-app-token': ('acaece7d8da19e4b5d04e168913c70a76932682e', '3.5.0'),
        'rust-lang/crates-io-auth-action': ('3268eb413133e2960fa4ae0e963ca76380c54cd9', '1.0.6')
    }
    for path in Path(".github/workflows").glob("*.yml"):
        for action, sha in re.findall(r"uses: ([a-z0-9/-]+)@([^\s]+)", path.read_text()):
            if action not in actions or actions[action][0] != sha:
                w.note("Review action pin")
                continue
            github(w, action, actions[action][1], str(path))

    for path in Path("packages").glob("*/Cargo.toml"):
        w.cargo(str(path), workspace="Cargo.toml")
    w.npm("test/reference/package.json", skip={"better-auth", "@better-auth/core"},
          public={"@better-auth/"+name for name in
                  ("utils", "api-key", "passkey", "oauth-provider", "mcp")})
    path = Path("scripts/github/test.sh")
    rust = re.search(r"rust:([0-9.]+)-trixie", path.read_text())[1]
    github(w, "rust-lang/rust", rust, str(path), "rust")
