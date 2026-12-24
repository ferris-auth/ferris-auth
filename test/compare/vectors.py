RUST_FIXTURE_PASSWORD = "offline-fixture-only"


def post(path, body):
    return dict(method="POST", path="/api/auth/" + path, body=body)


def login(**fields):
    data = dict(username="sample", password=RUST_FIXTURE_PASSWORD)
    return post("sign-in/username", data | fields)


read = dict(method="GET", path="/api/auth/get-session")
out = post("sign-out", {})
start = ("login", login())
active = ("active", read)
empty = ("empty", read)
flows = {
    "core": [empty, start, active, ("logout", out), empty],
    "password": [("reject", login(password="wrong-fixture-password")), empty],
    "unknown": [("reject", login(username="unknownfixture")), empty],
    "required": [("reject", post("sign-in/username", {"username": "sample"})), empty],
    "jar": [start, ("empty", read | {"cookie": ""}), active],
}
for action in ("revoke", "ban", "leave"):
    flows[action] = [start, active, ("control", {"action": action}), empty]


def get(path):
    return dict(method="GET", path="/api/auth/"+path)


flows["teams"] = [
    start, ("org", get("organization/list")),
    ("team", post("organization/create-team", {"organizationId": "$org", "name": "Fixture"})),
    ("teams", get("organization/list-teams?organizationId=$org")),
]
for key in ("user", "organization"):
    fields = dict(configId=key)
    query = "?configId="+key
    if key == "organization":
        fields["organizationId"] = "$org"
        query += "&organizationId=$org"
    listing = get("api-key/list"+query)
    flows[key] = [start, ("org", get("organization/list")),
                  ("key", post("api-key/create", fields | dict(name="fixture"))),
                  ("keys", listing), ("delete", post("api-key/delete", dict(keyId="$key", configId=key))),
                  ("gone", listing)]
