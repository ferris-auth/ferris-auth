"""Exercise the standalone provenance schema against the real SQLite triggers."""
import re
import sqlite3
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
AUTH = ROOT / "packages/ferris-auth"
FRAGMENT = ROOT / "packages/api-key/src/provenance/sqlite.sql"


def switch_sql(enable):
    source = (ROOT / "packages/api-key/src/direct/sql.rs").read_text()

    def constant(name):
        return re.search('const ' + name + r': &str = "([^"]+)";', source).group(1)

    switch = source.split('pub(super) fn switch_manual', 1)[1]
    sql = re.search(r'format!\("(.*?)"\)', switch, re.S).group(1)
    extra = re.search(r'if enable \{\s*"([^"]+)"', switch).group(1) if enable else ""
    return sql.replace("{ISSUER}", constant("ISSUER")).replace(
        "{KEY_RULES}", constant("KEY_RULES")
    ).replace("{provenance}", extra)


def fixture():
    db = sqlite3.connect(":memory:")
    db.executescript((AUTH / "tests/schema.sql").read_text())
    db.executescript((AUTH / "src/db/session-triggers.sql").read_text())
    db.executescript("""
        INSERT INTO user(id) VALUES('owner'),('peer');
        INSERT INTO organization(id,slug) VALUES('scope','scope'),('other','other');
        INSERT INTO member VALUES('old','owner','scope','admin',1),
          ('unrelated','peer','other','member',1);
    """)
    seed(db, "legacy", enabled=0)
    seed(db, "control", issuer="peer", org="other")
    db.commit()
    db.executescript(FRAGMENT.read_text())
    assert db.execute("SELECT count(*) FROM key_manual_disable").fetchone() == (0,)
    return db


def seed(db, key, *, enabled=1, issuer="owner", org="scope"):
    db.execute(
        """INSERT INTO apikey(id,configId,referenceId,key,enabled,expiresAt,remaining,
           rateLimitEnabled,rateLimitMax,rateLimitTimeWindow)
           VALUES(?,'user',?,?,?,?,2,1,10,86400000)""", (key, issuer, key, enabled, 100)
    )
    db.execute("INSERT INTO key_scope(keyId,organizationId,issuerId) VALUES(?,?,?)",
               (key, org, issuer))


def disable(db, key):
    # The runtime will include live session, ownership and scope predicates.
    updated = db.execute(switch_sql(False), (0, 1, key, 1, 1)).rowcount
    if updated:
        db.execute("INSERT INTO key_manual_disable VALUES(?)", (key,))
    return updated


def restore(db, key):
    return db.execute(switch_sql(True), (1, 1, key, 0, 1)).rowcount


def terminal(db, key):
    assert db.execute("SELECT enabled,remaining FROM apikey WHERE id=?", (key,)
                      ).fetchone() == (0, 2)
    assert not disable(db, key)
    assert not restore(db, key)
