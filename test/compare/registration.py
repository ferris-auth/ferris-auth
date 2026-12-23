"""Compare a Rust runtime export against the actual configured JS library."""
import json
import os
from pathlib import Path
import subprocess
import sys

here = Path(__file__).resolve().parent
native = json.loads(subprocess.check_output([os.getenv("NODE", "node"), "activation.mjs"], cwd=here))
rust = json.loads(Path(sys.argv[1]).read_text()) if len(sys.argv) == 2 else {}
issues = []
for profile, expected in native.items():
    observed = rust.get(profile)
    if observed is None or observed.get("unsupported"):
        verdict = "missing"
    elif observed == expected:
        verdict = "match"
    else:
        changed = [k for k in expected.keys() | observed.keys() if observed.get(k) != expected.get(k)]
        verdict = "diff:" + ",".join(sorted(changed))
    if verdict != "match":
        issues.append(profile)
    print(profile, "upstream", expected.get("error", ""),
          len(expected.get("api", [])), "API entries", len(expected.get("columns", [])),
          "fields", "rust", verdict)
for extra in rust.keys() - native.keys():
    print("unexpected", extra)
    issues.append(extra)
sys.exit(int(bool(issues)))
