CREATE FUNCTION auth_revoke_member() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 DELETE FROM session WHERE "userId"=OLD."userId"
  AND "activeOrganizationId"=OLD."organizationId";
 UPDATE apikey SET enabled=false WHERE id IN (SELECT "keyId" FROM key_scope -- requires api-key
  WHERE "issuerId"=OLD."userId" AND "organizationId"=OLD."organizationId"); -- requires api-key
 RETURN NULL;
END $$;
-- next
CREATE TRIGGER invalidate_member AFTER DELETE ON member
 FOR EACH ROW EXECUTE FUNCTION auth_revoke_member();
-- next
CREATE TRIGGER invalidate_demoted AFTER UPDATE OF role,"organizationId","userId"
 ON member FOR EACH ROW WHEN (NEW.role NOT IN ('admin','owner')
 OR NEW."userId"<>OLD."userId" OR NEW."organizationId"<>OLD."organizationId")
 EXECUTE FUNCTION auth_revoke_member();
-- next
CREATE TRIGGER invalidate_replaced AFTER UPDATE OF id ON member
 FOR EACH ROW WHEN (NEW.id<>OLD.id) EXECUTE FUNCTION auth_revoke_member();
-- next
CREATE FUNCTION auth_revoke_person() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 DELETE FROM session WHERE "userId"=OLD.id;
 UPDATE apikey SET enabled=false WHERE id IN -- requires api-key
  (SELECT "keyId" FROM key_scope WHERE "issuerId"=OLD.id); -- requires api-key
 RETURN OLD;
END $$;
-- next
CREATE TRIGGER invalidate_banned AFTER UPDATE OF banned ON "user"
 FOR EACH ROW WHEN (NEW.banned) EXECUTE FUNCTION auth_revoke_person();
-- next
CREATE TRIGGER invalidate_removed BEFORE DELETE ON "user"
 FOR EACH ROW EXECUTE FUNCTION auth_revoke_person();
-- next
CREATE FUNCTION auth_revoke_organization() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 DELETE FROM session WHERE "activeOrganizationId"=OLD.id;
 UPDATE apikey SET enabled=false WHERE ("configId"='organization' AND "referenceId"=OLD.id) -- requires api-key
  OR id IN (SELECT "keyId" FROM key_scope WHERE "organizationId"=OLD.id); -- requires api-key
 RETURN OLD;
END $$;
-- next
CREATE TRIGGER organization_removed BEFORE DELETE ON organization
 FOR EACH ROW EXECUTE FUNCTION auth_revoke_organization();
