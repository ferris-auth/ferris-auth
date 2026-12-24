CREATE TABLE passkey (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 name text,
 "publicKey" text NOT NULL,
 "userId" text NOT NULL REFERENCES "user" ON DELETE CASCADE,
 "credentialID" text UNIQUE NOT NULL,
 counter bigint NOT NULL CHECK (counter BETWEEN 0 AND 4294967295),
 "deviceType" text NOT NULL,
 "backedUp" boolean NOT NULL,
 transports text,
 "createdAt" bigint NOT NULL,
 aaguid text
);
-- next
CREATE INDEX passkey_user ON passkey ("userId");
-- next
CREATE TRIGGER passkey_owner BEFORE INSERT ON passkey
 FOR EACH ROW EXECUTE FUNCTION auth_human();
-- next
CREATE TRIGGER fixed_passkey BEFORE UPDATE OF "userId" ON passkey
 FOR EACH ROW WHEN (NEW."userId"<>OLD."userId") EXECUTE FUNCTION auth_immutable();
