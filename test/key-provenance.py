"""Run the standalone API-key provenance fixture without compiler or server."""
from key_provenance_fixture import disable, fixture, restore, seed, terminal

with fixture() as db:
    assert not restore(db, "legacy")
    terminal(db, "legacy")
    for key in ("rename", "explicit_revoke", "member"):
        seed(db, key)
        assert disable(db, key)
    db.execute("UPDATE apikey SET name='Edited' WHERE id='rename'")
    assert restore(db, "rename")
    assert restore(db, "rename")  # An active key accepts a repeated enable.
    db.execute("UPDATE apikey SET enabled=0 WHERE id='explicit_revoke'")
    terminal(db, "explicit_revoke")
    db.execute("DELETE FROM member WHERE id='old'")
    db.execute("INSERT INTO member VALUES('new','owner','scope','admin',2)")
    terminal(db, "member")
    seed(db, "after_rejoin")
    assert disable(db, "after_rejoin")
    db.execute("UPDATE user SET banned=1 WHERE id='owner'")
    db.execute("UPDATE user SET banned=0 WHERE id='owner'")
    terminal(db, "after_rejoin")
    seed(db, "after_unban")
    assert disable(db, "after_unban")
    db.execute("UPDATE member SET role='member' WHERE id='new'")
    db.execute("UPDATE member SET role='admin' WHERE id='new'")
    terminal(db, "after_unban")
    for key, table, column in [("lost_scope", "key_scope", "keyId"),
                               ("purged", "apikey", "id")]:
        seed(db, key)
        assert disable(db, key)
        db.execute(f"DELETE FROM {table} WHERE {column}=?", (key,))
        assert db.execute("SELECT 1 FROM key_manual_disable WHERE keyId=?",
                          (key,)).fetchone() is None
    db.execute("INSERT INTO key_scope(keyId,organizationId,issuerId) "
               "VALUES('lost_scope','scope','owner')")
    assert not restore(db, "lost_scope")
    seed(db, "rollback")
    db.execute("SAVEPOINT before_disable")
    assert disable(db, "rollback")
    db.execute("ROLLBACK TO before_disable")
    db.execute("RELEASE before_disable")
    assert db.execute("SELECT enabled FROM apikey WHERE id='rollback'").fetchone() == (1,)
    assert db.execute("SELECT count(*) FROM key_manual_disable WHERE keyId='rollback'").fetchone() == (0,)
    assert db.execute("SELECT enabled,remaining FROM apikey WHERE id='control'"
                      ).fetchone() == (1, 2)
print("SQLite provenance fixture passed")
