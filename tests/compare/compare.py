from extra import extension
from datetime import datetime
from uuid import UUID


def normalized(data):
    ids = {}
    for reply in data:
        b = reply.get("body")
        if isinstance(b, list) and b and b[0].get("slug"):
            ids[b[0]["id"]] = "org"
        if isinstance(b, dict):
            for kind in ("user","session"):
                if isinstance(b.get(kind),dict) and "id" in b[kind]:
                    ids.setdefault(b[kind]["id"],kind)
                    if ids[b[kind]["id"]] != kind:
                        raise ValueError("ambiguous identity")
    if len(set(ids.values())) != len(ids):
        raise ValueError("identity changed")

    def transform(value, key=""):
        if isinstance(value, list):
            return [transform(v) for v in value]
        if isinstance(value, dict):
            row = {k: transform(v, k) for k, v in value.items()}
            if all(isinstance(value.get(k), str) for k in ("expiresAt", "createdAt")):
                diff = datetime.fromisoformat(value["expiresAt"]) - datetime.fromisoformat(value["createdAt"])
                row["expiresAt"] = round(diff.total_seconds())
            return row
        if isinstance(value, str):
            if key in ("id", "userId", "activeOrganizationId", "activeTeamId", "referenceId", "organizationId"):
                if UUID(value).version != 7:
                    raise ValueError("invalid id")
                return ids.setdefault(value, 1+sum(type(v) is int for v in ids.values()))
            if key in ("createdAt", "updatedAt", "expiresAt"):
                if not datetime.fromisoformat(value).tzinfo:
                    raise ValueError("invalid timestamp")
                return "<timestamp>"
        return value
    return [transform(v) for v in data]


def diff(a, b, path=""):
    if type(a) is not type(b):
        return {path}
    if isinstance(a, list) and len(a) == len(b):
        return set().union(*(diff(x,y,path+"[].") for x,y in zip(a,b)))
    if isinstance(a, dict):
        gaps = {path+k for k in a.keys() ^ b.keys()}
        for k in a.keys() & b.keys():
            gaps |= diff(a[k], b[k], path+k+".")
        return {p.rstrip(".") for p in gaps}
    return set() if a == b else {path.rstrip(".")}


def check(step, res):
    if not isinstance(res, dict) or res.get("unsupported"):
        return "missing"
    if step == "control":
        return "ok" if res.get("ok") is True else "missing"
    if res.get("status") in (404, 405, 501):
        return "missing"
    if not all(type(res.get(k)) is bool for k in ("cookieSet", "cookieCleared")):
        return "bad-cookie-envelope"
    if "body" not in res:
        return "bad-body"
    code, body = res.get("status"), res["body"]
    if step not in ("login", "active", "empty", "reject", "logout"):
        return extension(step, body, code)
    obj = body if isinstance(body, dict) else {}
    user = obj.get("user") or {}
    session = obj.get("session") or {}
    valid = {
        "login": code == 200 and user.get("id") and res["cookieSet"],
        "active": code == 200 and session.get("id") and user.get("id")
        and session.get("userId", user.get("id")) == user.get("id"),
        "empty": (code == 200 and body is None or code in (401, 403))
        and not user and not session and not res["cookieSet"],
        "reject": code in (400, 401, 403, 422) and not user and not session
        and bool(obj.get("code")) and bool(obj.get("message")) and not res["cookieSet"],
        "logout": code == 200 and obj.get("success") is True and res["cookieCleared"],
    }
    return "ok" if valid[step] else "unexpected"
