CREATE TABLE apikey (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 "configId" text NOT NULL DEFAULT 'default',
 name text,
 start text,
 "referenceId" text NOT NULL CHECK (auth_v7("referenceId")),
 prefix text,
 "key" text UNIQUE NOT NULL,
 "refillInterval" bigint,
 "refillAmount" bigint,
 "lastRefillAt" bigint,
 enabled boolean NOT NULL DEFAULT true,
 "rateLimitEnabled" boolean NOT NULL DEFAULT true,
 "rateLimitTimeWindow" bigint,
 "rateLimitMax" bigint,
 "requestCount" bigint NOT NULL DEFAULT 0,
 remaining bigint,
 "lastRequest" bigint,
 "expiresAt" bigint,
 "createdAt" bigint NOT NULL,
 "updatedAt" bigint NOT NULL,
 permissions text,
 metadata text
);
-- next
CREATE INDEX key_reference ON apikey ("configId","referenceId");
-- next
CREATE TABLE key_scope (
 "keyId" text PRIMARY KEY REFERENCES apikey ON DELETE CASCADE,
 "organizationId" text NOT NULL REFERENCES organization ON DELETE CASCADE,
 "issuerId" text NOT NULL REFERENCES "user" ON DELETE CASCADE,
 "windowStart" bigint
);
-- next
CREATE INDEX key_issuer ON key_scope ("issuerId","organizationId");
-- next
CREATE TRIGGER immutable_scope BEFORE UPDATE OF "keyId","issuerId","organizationId"
 ON key_scope FOR EACH ROW EXECUTE FUNCTION auth_immutable();
-- next
CREATE TRIGGER immutable_reference BEFORE UPDATE OF id,"configId","referenceId"
 ON apikey FOR EACH ROW EXECUTE FUNCTION auth_immutable();
-- next
CREATE FUNCTION auth_advance_window() RETURNS trigger
 LANGUAGE plpgsql SET search_path FROM CURRENT AS $$
BEGIN
 UPDATE key_scope SET "windowStart"=NEW."lastRequest" WHERE "keyId"=NEW.id;
 RETURN NULL;
END $$;
-- next
CREATE TRIGGER advance_window AFTER UPDATE OF "lastRequest" ON apikey
 FOR EACH ROW WHEN (NEW."requestCount"=1) EXECUTE FUNCTION auth_advance_window();
