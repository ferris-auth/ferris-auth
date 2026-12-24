from pathlib import Path
import tomllib
import unittest

from gh_stage import MSRV, NAMES


class RustVersion(unittest.TestCase):
    def test_inherited_by_all_members(self):
        self.assertRegex(MSRV, r"^1\.[0-9]+\.[0-9]+$")
        names = []
        for path in Path("packages").glob("*/Cargo.toml"):
            package = tomllib.loads(path.read_text())["package"]
            self.assertEqual(package["rust-version"], {"workspace": True}, path)
            names.append(package["name"])
        self.assertCountEqual(names, NAMES)

    def test_ci_uses_the_declared_compiler(self):
        script = Path("scripts/github/test.sh").read_text()
        self.assertIn(f"image=rust:{MSRV}-trixie\n", script)
        self.assertIn('rustc --version', script)
        self.assertIn('rustc $floor', script)
        self.assertNotIn("--ignore-rust-version", script)

    def test_documented_floor(self):
        for path in ("README.md", "docs/content/docs/installation.md"):
            self.assertIn(MSRV, Path(path).read_text())
