"""Export to an absent directory outside the checkout. Reject unreviewed input."""
import hashlib
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
site = root / "docs/site"
plugins = root / "docs/content/docs/plugins"
files = {name: root/name for name in ["LICENSE","LICENSE-BETTER-AUTH.md"]}
for name in ("build.mjs","style.css","wrangler.json","pages/index.md",
             "pages/setup.md","pages/api.md"):
    files[name] = site/name
files["pages/client.md"] = root/"docs/content/docs/concepts/client.md"
for name in ("username","admin","organization","api-key","2fa","passkey",
             "last-login-method","phone-number","jwt","mcp","agent-auth"):
    files["pages/"+name+".md"] = plugins/(name+("/index" if name=="api-key" else "")+".md")


def export(out):
    if root in out.parents or out == root:
        raise ValueError("export outside checkout")
    reviewed = (site/"approved.txt").read_text().splitlines()
    data = {name: path.read_bytes() for name,path in files.items()}
    actual = [hashlib.sha256(data[n]).hexdigest()+"  "+n for n in sorted(data)]
    if actual != reviewed:
        raise ValueError("public inputs changed, review before approving hashes")
    out.mkdir()
    (out/"pages").mkdir()
    for name, content in data.items():
        (out/name).write_bytes(content)


if __name__ == "__main__":
    export(Path(sys.argv[1]).resolve())
