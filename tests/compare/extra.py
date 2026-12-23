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
