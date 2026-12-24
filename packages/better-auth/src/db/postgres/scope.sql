CREATE FUNCTION auth_key_reference() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 IF NOT ((NEW."configId"='user' AND EXISTS (
          SELECT 1 FROM "user" WHERE id=NEW."referenceId" AND role<>'virtual'))
      OR (NEW."configId"='organization' AND EXISTS (
          SELECT 1 FROM organization WHERE id=NEW."referenceId"))) THEN
  RAISE EXCEPTION 'Invalid key reference' USING ERRCODE='23514';
 END IF;
 RETURN NEW;
END $$;
-- next
CREATE TRIGGER human_key BEFORE INSERT ON apikey
 FOR EACH ROW EXECUTE FUNCTION auth_key_reference();
-- next
CREATE FUNCTION auth_key_scope() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 PERFORM 1 FROM apikey k JOIN member m ON m."userId"=NEW."issuerId"
 JOIN "user" u ON u.id=m."userId" AND u.role<>'virtual'
 WHERE k.id=NEW."keyId" AND m."organizationId"=NEW."organizationId"
 AND ((k."configId"='user' AND k."referenceId"=NEW."issuerId")
   OR (k."configId"='organization' AND k."referenceId"=NEW."organizationId"
       AND m.role IN ('owner','admin')))
 FOR SHARE OF k,m,u;
 IF NOT FOUND THEN
  RAISE EXCEPTION 'Invalid API key scope' USING ERRCODE='23514';
 END IF;
 RETURN NEW;
END $$;
-- next
CREATE TRIGGER scope_binding BEFORE INSERT ON key_scope
 FOR EACH ROW EXECUTE FUNCTION auth_key_scope();
