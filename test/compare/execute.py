import json
import os
from pathlib import Path
import shlex
import subprocess
import selectors


def invoke(command, directory, flow, tmp):
    env = {k: os.environ[k] for k in ("HOME", "PATH") if k in os.environ}
    env["PATH"] = str(Path.home()/".cargo/bin") + ":" + env["PATH"]
    env.update(CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=os.getenv("CARGO_TARGET_DIR",tmp),
               NO_COLOR="1", BETTER_AUTH_TELEMETRY="0")
    rows, refs = [], {}
    with subprocess.Popen(shlex.split(command), cwd=directory, env=env, text=True,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL) as p, selectors.DefaultSelector() as sel:
        sel.register(p.stdout, selectors.EVENT_READ)
        try:
            for step, req in flow:
                line = json.dumps(req)
                for name, val in refs.items():
                    line = line.replace("$"+name, str(val))
                if "$" in line:
                    rows.append({"unsupported": True})
                    continue
                print(line, file=p.stdin, flush=True)
                if not sel.select(180):
                    raise TimeoutError("no adapter reply")
                reply = json.loads(p.stdout.readline())
                rows.append(reply)
                b = reply.get("body")
                if step == "org" and isinstance(b, list) and b:
                    refs[step] = b[0]["id"]
                if step == "key" and isinstance(b, dict) and b.get("id"):
                    refs[step] = b["id"]
            p.stdin.close()
            if p.wait(timeout=10) or p.stdout.read().strip():
                raise RuntimeError("adapter failure")
        finally:
            if p.poll() is None:
                p.kill()
    return rows


def settings():
    here = Path(__file__).resolve().parent
    default = here.parent.parent
    return [(os.getenv("REF_CMD", "node parity.mjs"), here.parent / "reference"),
            (os.getenv("RUST_CMD", "cargo run --offline --locked --quiet --example parity"),
             Path(os.getenv("RUST_DIR", default)))]
