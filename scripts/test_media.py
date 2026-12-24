from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from patch import MEDIA, check_file


class MediaTests(unittest.TestCase):
    def test_exact_path_and_content(self):
        self.assertEqual(len(MEDIA), 2)
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            data = b"x" * 65536
            for path in MEDIA:
                target = root / path
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(data)
                with self.assertRaises(ValueError):
                    check_file(path, root)
                with patch.dict(MEDIA, {path: sha256(data).hexdigest()}):
                    check_file(path, root)
                    target.write_bytes(b"x")
                    with self.assertRaises(ValueError):
                        check_file(path, root)
                    target.unlink()
                    (root / "copy").write_bytes(data)
                    target.symlink_to(root / "copy")
                    with self.assertRaises(ValueError):
                        check_file(path, root)
                large = data + b"x"
                target.unlink()
                target.write_bytes(large)
                with patch.dict(MEDIA, {path: sha256(large).hexdigest()}):
                    with self.assertRaises(ValueError):
                        check_file(path, root)

    def test_other_files(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            for path in ("code.rs", "avatar.png", "docs/website/static/avatar.png.py"):
                target = root / path
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(b"x" * 3999)
                check_file(path, root)
                target.write_bytes(b"x" * 4000)
                with self.assertRaises(ValueError):
                    check_file(path, root)
