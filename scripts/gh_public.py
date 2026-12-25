"""Catch up via GitHub's public release listing when its shared API quota runs out."""
import http.client
import json
import re
from html.parser import HTMLParser
from upstream_releases import CORE, numeric

PATH = "/better-auth/better-auth/releases"


def fetch(page):
    conn = http.client.HTTPSConnection("github.com", timeout=25)
    try:
        conn.request("GET", PATH + f"?page={page}",
                     headers={"User-Agent": "Ferris-Auth-Release-Watch"})
        r = conn.getresponse()
        raw = r.read(4_000_001)
        if r.status != 200 or len(raw) > 4_000_000:
            raise RuntimeError("release listing unavailable")
        return raw.decode()
    finally:
        conn.close()


class ReleaseMetadata(HTMLParser):
    def __init__(self):
        super().__init__()
        self.json_script = False
        self.data = []

    def handle_starttag(self, tag, attrs):
        if tag == "script":
            self.json_script = dict(attrs).get("type") == "application/json"

    def handle_endtag(self, tag):
        if tag == "script":
            self.json_script = False

    def handle_data(self, data):
        if self.json_script:
            self.data.append(data)


def releases(html, page):
    metadata = ReleaseMetadata()
    metadata.feed(html)
    metadata.close()
    route, = [json.loads(x)["payload"]["releasesIndexRoute"]
              for x in metadata.data if '"releasesIndexRoute":' in x]
    entries = re.findall(r'<section id="release-([^"]+)"(.*?)</section>', html, re.S)
    if (not entries or route["repository"]["id"] != 803014189
            or int(route["page"]) != page or route["selectedPage"] != "releases"
            or [x["anchorId"] for x in route["toc"]] != ["release-"+t for t, _ in entries]):
        raise ValueError("unexpected upstream listing")
    for tag, body in entries:
        if not tag.startswith("v") or not CORE.fullmatch(tag[1:]):
            continue
        title = body.split("<relative-time", 1)
        if len(title) != 2 or f'href="{PATH}/tag/{tag}"' not in title[0]:
            raise ValueError("invalid release heading")
        if re.search(r"pre[- ]?release|draft", title[0], re.I):
            continue
        yield tag[1:]


def listing(base):
    found = set()
    for page in range(1, 11):
        html = fetch(page)
        versions = list(releases(html, page))
        found.update(v for v in versions if numeric(v) > numeric(base))
        if base in versions:
            print("Public release listing covered baseline in", page, "pages")
            return sorted(found, key=numeric)
        if f'href="{PATH}?page={page+1}"' not in html:
            break
    raise RuntimeError("public listing did not reach the baseline")
