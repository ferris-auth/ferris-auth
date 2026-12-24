"""Use fixed public endpoints, no redirects, and never include HTTP payloads in errors."""
from email.utils import parsedate_to_datetime
from http.client import HTTPSConnection
import math
import time

from gh_stage import URL

LIMIT = 8 * 1024 * 1024
UPLOAD = ("crates.io", "/api/v1/crates/new")


class Limited(RuntimeError):
    pass


def delay(value, now):
    if not value:
        raise ValueError("missing Retry-After")
    seconds = int(value) if value.isdecimal() else parsedate_to_datetime(value).timestamp()-now
    return max(1, math.ceil(seconds)+1)


def request(host, path, data=None, token=None):
    headers = {"User-Agent": f"FerrisAuthRelease/1.0 (+{URL})"}
    if data is not None or token is not None:
        if (host, path) != UPLOAD or not token or not data:
            raise ValueError("unexpected upload target")
        headers.update({"Content-Type": "application/octet-stream", "Authorization": token})
    elif host not in ("index.crates.io", "static.crates.io"):
        raise ValueError("unexpected read target")
    c = HTTPSConnection(host, timeout=40)
    try:
        c.request("GET" if data is None else "PUT", path, body=data, headers=headers)
        r = c.getresponse()
        if r.status == 404 and data is None:
            return None
        if r.status == 429 and data is not None:
            raise Limited(delay(r.getheader("Retry-After"), time.time()))
        if r.status != 200:
            raise RuntimeError(f"{host}: HTTP {r.status}")
        raw = r.read(LIMIT + 1)
        if len(raw) > LIMIT:
            raise ValueError("oversized response")
        return raw
    finally:
        c.close()
