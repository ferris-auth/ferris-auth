from collections import Counter
import sys
from tempfile import TemporaryDirectory
from compare import check, normalized, diff
from vectors import flows
from execute import settings, invoke


def classify(name, step, left, right):
    if right is None:
        if name in ("ban","leave") and step=="empty" and check("active",left)=="ok":
            return "missing","native session remains active"
        return "missing", "no Rust adapter"
    l, r = check(step, left), check(step, right)
    if "missing" in (l, r):
        return "missing", f"reference={l} rust={r}"
    if step == "control":
        return "fixture", "mutation acknowledged"
    fields = diff(left, right)
    changed = ",".join(sorted(fields)) or "-"
    if name in ("ban", "leave") and step == "empty" and check("active", left) == "ok":
        if r == "ok":
            return "profile", "native session present, strict policy denies"
        return "fail", "strict policy must deny"
    if l != "ok" or r != "ok":
        return "fail", f"reference={l} rust={r}"
    if not fields:
        return "exact", "-"
    if step in ("login", "active") and all(
        k in ("body.redirect", "body.token", "body.session.activeOrganizationId",
              "body.session.expiresAt", "body.session.token", "body.session.home")
        or k.startswith("body.user.phoneNumber") for k in fields
    ):
        return "profile", changed
    return "difference", changed


def run():
    totals = Counter()
    js, rs = settings()
    absent = "--reference-only" in sys.argv
    with TemporaryDirectory() as tmp:
        for name, flow in flows.items():
            a = normalized(invoke(*js, flow, tmp))
            b = [None]*len(flow) if absent else normalized(invoke(*rs, flow, tmp))
            for (step, _), x, y in zip(flow, a, b, strict=True):
                tag, note = classify(name, step, x, y)
                totals[tag] += 1
                def brief(z):
                    if not z:
                        return "-"
                    body = z.get("body") or {}
                    if not isinstance(body, dict): body = {}
                    return str(z.get("status", check(step, z))) + "/" + str(body.get("code",check(step,z)))
                print(name, step, brief(x), brief(y), tag, note, flush=True)
    print(dict(totals))
    return int(bool(totals.keys() - {"exact", "fixture", "profile"}))


if __name__ == "__main__":
    sys.exit(run())
