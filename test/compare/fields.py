from compare import check, diff


def split(flow, step, a, b):
    if "missing" in (check(step,a),check(step,b)):
        return "missing", "unsupported"
    if step == "control":
        return "fixture", "mutation acknowledged"
    changes = diff(a,b)
    groups = {"policy": set(), "config": set(), "extension": set()}
    if flow in ("ban","leave") and step=="empty" and check("active",a)=="ok":
        if check(step,b)!="ok" or b.get("body") is not None:
            return "fail", "revocation"
        groups["policy"].add("body")
    elif check(step,a)!="ok" or check(step,b)!="ok":
        return "fail", "unexpected response " + ",".join(sorted(changes))
    elif step in ("login","active"):
        x,y = a["body"],b["body"]
        k = "body."
        if step=="active":
            x,y=x["session"],y["session"]
            k+="session."
            if x.get("expiresAt")==43200 and y.get("expiresAt")==28800:
                groups["config"].add(k+"expiresAt")
            org=y.get("activeOrganizationId")
            if "activeOrganizationId" in x and x["activeOrganizationId"] is None and type(org) is int and org>0:
                groups["policy"].add(k+"activeOrganizationId")
            if "home" not in x and y.get("home") is True:
                groups["extension"].add(k+"home")
        if x.get("token")=="<redacted>" and "token" not in y:
            groups["policy"].add(k+"token")
        for field, default in (("phoneNumber",None),("phoneNumberVerified",False)):
            user=a["body"]["user"]
            if field in user and user[field] is default and field not in b["body"]["user"]:
                groups["config"].add("body.user."+field)
    other = changes.difference(*groups.values())
    groups["other"]=other
    note=" ".join(k+"="+",".join(sorted(v)) for k,v in groups.items() if v)
    return ("difference" if other else "profile" if changes else "exact"), note or "-"
