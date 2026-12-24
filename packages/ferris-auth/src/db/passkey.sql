-- plugin passkey
CREATE TABLE passkey(
 id TEXT PRIMARY KEY NOT NULL, name TEXT, publicKey TEXT NOT NULL,
 userId TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE, credentialID TEXT UNIQUE NOT NULL,
 counter INTEGER NOT NULL CHECK(counter BETWEEN 0 AND 4294967295), deviceType TEXT NOT NULL,
 backedUp INTEGER NOT NULL, transports TEXT, createdAt INTEGER NOT NULL, aaguid TEXT,
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(userId) IN ('text','null') AND length(CAST(userId AS BLOB))=36
   AND userId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(userId,'-',''))=32 AND replace(userId,'-','') NOT GLOB '*[^0-9a-f]*')
);
-- plugin passkey
CREATE INDEX passkey_user ON passkey(userId);
