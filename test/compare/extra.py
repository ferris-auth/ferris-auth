def extension(step, body, status):
    if status != 200:
        return "unexpected"
    if step in ("org", "teams"):
        label = "Home" if step == "org" else "Fixture"
        valid = isinstance(body, list) and len(body) == 1 and body[0].get("id") and body[0].get("name") == label
    elif not isinstance(body, dict):
        valid = False
    elif step == "team":
        valid = body.get("id") and body.get("organizationId") and body.get("name") == "Fixture"
    elif step == "key":
        valid = body.get("id") and body.get("key") == "<redacted>" and body.get("name") == "fixture"
    elif step == "keys":
        keys = body.get("apiKeys")
        valid = body.get("total") == 1 and keys and len(keys) == 1 and "key" not in keys[0]
    elif step == "delete":
        valid = body.get("success") is True
    elif step == "gone":
        valid = body.get("total") == 0 and body.get("apiKeys") == []
    else:
        valid = False
    return "ok" if valid else "unexpected"


def strict_profile(step, left, right):
    if step not in ("login","active"):
        return False
    from copy import deepcopy
    expected = deepcopy(left)
    b = expected["body"]
    user = b["user"]
    if user.pop("phoneNumber", None) is not None or user.pop("phoneNumberVerified", False):
        return False
    if step == "login":
        if b.pop("token", None) != "<redacted>":
            return False
    else:
        s = b["session"]
        if s.pop("token", None) != "<redacted>" or s.get("expiresAt") != 43200:
            return False
        org = right["body"]["session"].get("activeOrganizationId")
        if s.get("activeOrganizationId") is not None or type(org) is not int or org <= 0:
            return False
        s.update(home=True, activeOrganizationId=org, expiresAt=28800)
    from compare import diff
    return not diff(expected,right)
