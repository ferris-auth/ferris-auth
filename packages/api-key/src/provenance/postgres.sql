CREATE TABLE key_manual_disable (
 "keyId" text PRIMARY KEY REFERENCES key_scope("keyId") ON DELETE CASCADE
);
-- next
CREATE FUNCTION auth_clear_manual_key_disable() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 DELETE FROM key_manual_disable WHERE "keyId"=OLD.id;
 RETURN NULL;
END $$;
-- next
CREATE TRIGGER key_manual_disable_on_enabled_write
 AFTER UPDATE OF enabled ON apikey
 FOR EACH ROW EXECUTE FUNCTION auth_clear_manual_key_disable();
