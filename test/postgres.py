"""Run synthetic adapter tests in a new Unix-socket-only PostgreSQL cluster."""
from pathlib import Path
import os
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
env = {k: v for k, v in os.environ.items() if not k.startswith("PG")}
env.pop("DATABASE_URL", None)
env["CARGO_NET_OFFLINE"] = "true"
env.update(PGUSER="postgres", PGDATABASE="postgres", PGPORT="5432")


def run(*args):
    subprocess.run(args, cwd=root, check=True, env=env)


with tempfile.TemporaryDirectory(prefix="auth-pg-", dir="/tmp") as folder:
    env.update(PGHOST=folder, TEST_PG=folder, PGDATA=folder + "/data")
    run("initdb", "--auth-local=trust", "--auth-host=reject", "-U", "postgres",
        "--no-locale", "-E", "UTF8")
    flags = (f"-k {folder} -c listen_addresses='' -p 5432 "
             "-c log_min_messages=panic -c log_min_error_statement=panic")
    run("pg_ctl", "-l", folder + "/server.log", "-o", flags, "-w", "start")
    try:
        run("createdb", "auth_fixture")
        run("createdb", "auth_install")
        for name in ("last_login_cookie", "last_login_database"):
            run("createdb", name)
        for n in range(9):
            run("createdb", f"profile_{n}")
        for package, target in (("ferris-auth-core", "postgres"),
                                ("ferris-auth", "schema"), ("ferris-auth", "postgres"),
                                ("ferris-auth", "last_login_postgres"),
                                ("ferris-auth", "postgres_install")):
            run("cargo", "test", "--locked", "-p", package, "--features", "postgres",
                "--test", target, "--", "--ignored", "--test-threads=1")
    finally:
        run("pg_ctl", "-w", "-m", "fast", "stop")
