CREATE TABLE key_manual_disable (
 keyId TEXT PRIMARY KEY NOT NULL REFERENCES key_scope(keyId) ON DELETE CASCADE
);
CREATE TRIGGER key_manual_disable_on_enabled_write
 AFTER UPDATE OF enabled ON apikey
BEGIN
 DELETE FROM key_manual_disable WHERE keyId=OLD.id;
END;
CREATE TRIGGER key_manual_disable_on_key_delete
 AFTER DELETE ON apikey
BEGIN
 DELETE FROM key_manual_disable WHERE keyId=OLD.id;
END;
CREATE TRIGGER key_manual_disable_on_scope_delete
 AFTER DELETE ON key_scope
BEGIN
 DELETE FROM key_manual_disable WHERE keyId=OLD.keyId;
END;
