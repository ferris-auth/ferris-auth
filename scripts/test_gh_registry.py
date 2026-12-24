from hashlib import sha256
import json
from unittest import TestCase
from unittest.mock import Mock, patch
from gh_archives import dependency, frame
from gh_index import record
from gh_stage import MSRV
from gh_registry import sync, NAMES
from gh_transport import Limited, delay, request

V = "1.7.32-rust.9"


class Crates(TestCase):
    def setUp(self):
        self.packages = {}
        self.rows = {}
        self.put = []
        for name in NAMES:
            meta = dict(name=name, vers=V, deps=[], features={}, rust_version=MSRV)
            raw = frame(json.dumps(meta).encode()) + frame(name.encode())
            self.packages[name] = (sha256(name.encode()).hexdigest(), raw)
        self.enterContext(patch("gh_registry.request", self.send))
        self.sleep = self.enterContext(patch("gh_registry.time.sleep"))
        self.current = Mock()

    def send(self, host, path, body=None, auth=None):
        if auth:
            self.assertEqual((host, path), ("crates.io", "/api/v1/crates/new"))
            name = next(n for n, d in self.packages.items() if d[1] == body)
            self.assertNotIn(name, self.rows)
            self.put.append(name)
            if len(self.put) == 6:
                raise Limited(601)
            self.rows[name] = json.dumps(record(*self.packages[name])).encode()
            return b"{}"
        self.assertIsNone(body)
        if host == "static.crates.io":
            return path.split("/")[2].encode()
        self.assertEqual(host, "index.crates.io")
        return self.rows.get(path.split("/")[-1])

    def upload(self):
        sync(V, self.packages, "fixture", bootstrap=True, current=self.current)

    def test_rate_and_resume(self):
        self.upload()
        self.upload()
        sync(V, self.packages, bootstrap=True)
        self.assertEqual(self.put, [*NAMES[:6], *NAMES[5:]])
        self.assertEqual(self.current.call_count, 8)
        self.sleep.assert_any_call(601)
        self.assertEqual(delay("600", 0), 601)
        self.assertEqual(delay("Thu, 01 Jan 1970 00:00:05 GMT", 0), 6)
        with self.assertRaises(ValueError):
            delay(None, 0)

    def test_preflight(self):
        name = NAMES[-1]
        for change in (dict(rust_version=None), dict(rust_version="1.71"),
                       dict(vers="0.1.0"), dict(cksum="bad"), dict(yanked=True)):
            self.rows[name] = json.dumps(record(*self.packages[name]) | change).encode()
            with self.assertRaises(ValueError):
                self.upload()
        self.assertFalse(self.put)

    def test_uncertain(self):
        with patch("gh_registry.request", side_effect=[None]*8+[TimeoutError]) as send:
            with self.assertRaises(TimeoutError):
                self.upload()
            self.assertEqual(send.call_count, 9)
        with self.assertRaises(ValueError):
            request("example.org", "/api/v1/crates/new", b"data", "fixture")

    def test_aliases(self):
        for spec in (dict(version=V), dict(version="="+V, registry="other")):
            with self.assertRaises(ValueError):
                dependency(NAMES[-1], V, "alias", spec | dict(package=NAMES[0]), "normal")

    @patch("gh_transport.HTTPSConnection")
    def test_no_redirects(self, conn):
        conn.return_value.getresponse.return_value.status = 302
        with self.assertRaises(RuntimeError):
            request("crates.io", "/api/v1/crates/new", b"data", "fixture")
        conn.assert_called_once()
