"""One GitHub writer. Read the original Gitea history anonymously."""
import json
from depwatch.transport import send
from patch_gate import REPO, SERVER

API = "api.github.com"
LEGACY = SERVER.removeprefix("https://")
ISSUES = f"/repos/{REPO}/issues"


def history(host, headers):
    seen = set()
    for page in range(1, 1001):
        if host == API:
            path = ISSUES + f"?state=all&per_page=100&page={page}"
        elif host == LEGACY and not headers:
            path = "/api/v1" + ISSUES + f"?state=all&type=issues&limit=50&page={page}"
        else:
            raise ValueError("invalid issue scope")
        raw, info = send(host, path, headers)
        items = json.loads(raw)
        if not isinstance(items, list):
            raise ValueError("issue page")
        if not items:
            if (len(seen) < int(info.get("x-total-count", "-1"))
                    or 'rel="next"' in info.get("link", "")):
                raise ValueError("incomplete history")
            return
        for issue in items:
            n = issue["number"]
            if type(n) is not int or n in seen:
                raise ValueError("unstable issue pagination")
            seen.add(n)
            if issue.get("pull_request") is None:
                yield issue
    raise ValueError("too many pages")


class Issues:
    def __init__(self, token, write):
        if not token:
            raise ValueError("missing workflow token")
        self.headers = {"Authorization": "Bearer " + token,
                        "Accept": "application/vnd.github+json",
                        "Content-Type": "application/json"}
        self.write = write

    def rows(self):
        for host, headers in ((LEGACY, {}), (API, self.headers)):
            for issue in history(host, headers):
                yield issue["title"], issue.get("body") or ""

    def publish(self, payload):
        if not self.write or set(payload) != {"title", "body"}:
            raise ValueError("unexpected issue write")
        raw, _ = send(API, ISSUES, self.headers, payload)
        result = json.loads(raw)
        if (result.get("pull_request") is not None or type(result.get("number")) is not int
                or result["title"] != payload["title"]
                or result["body"].replace("\r\n", "\n") != payload["body"]):
            raise ValueError("unexpected issue response, inspect before retry")
        print("Opened issue", result["number"])
