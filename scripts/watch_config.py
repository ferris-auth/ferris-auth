from pathlib import Path
import re

REPO = "privatedevelopment/better-auth-rust"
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
    for path in Path(".gitea/workflows").glob("*.yml"):
        for ref in re.findall(r"actions/checkout@([^\s]+)", path.read_text()):
            if ref != "3d3c42e5aac5ba805825da76410c181273ba90b1":
                w.note("Review checkout pin")
                continue
            github(w, "actions/checkout", "7.0.1", str(path))

    for path in Path("packages").glob("*/Cargo.toml"):
        w.cargo(str(path), workspace="Cargo.toml")
    w.npm("test/reference/package.json", skip={"better-auth", "@better-auth/core"},
          public={"@better-auth/"+name for name in
                  ("utils", "api-key", "passkey", "oauth-provider", "mcp")})
    path = Path(".gitea/workflows/patch.yml")
    rust = re.search(r"rust:([0-9.]+)-trixie", path.read_text())[1]
    github(w, "rust-lang/rust", rust, str(path), "rust")
