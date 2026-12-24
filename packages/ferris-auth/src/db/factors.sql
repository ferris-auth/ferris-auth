-- plugin two-factor
CREATE TABLE twoFactor(
 id TEXT PRIMARY KEY NOT NULL, userId TEXT NOT NULL UNIQUE REFERENCES user(id) ON DELETE CASCADE,
 secret BLOB NOT NULL, backupCodes TEXT NOT NULL, verified INTEGER NOT NULL DEFAULT 0,
 failedVerificationCount INTEGER NOT NULL DEFAULT 0, lockedUntil INTEGER,
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(userId) IN ('text','null') AND length(CAST(userId AS BLOB))=36
   AND userId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(userId,'-',''))=32 AND replace(userId,'-','') NOT GLOB '*[^0-9a-f]*')
);
-- plugin api-key
CREATE TABLE apikey(
 id TEXT PRIMARY KEY NOT NULL, configId TEXT NOT NULL DEFAULT 'default',
 name TEXT, start TEXT, referenceId TEXT NOT NULL, prefix TEXT, "key" TEXT UNIQUE NOT NULL,
 refillInterval INTEGER, refillAmount INTEGER, lastRefillAt INTEGER,
 enabled INTEGER NOT NULL DEFAULT 1, rateLimitEnabled INTEGER NOT NULL DEFAULT 1,
 rateLimitTimeWindow INTEGER, rateLimitMax INTEGER, requestCount INTEGER NOT NULL DEFAULT 0,
 remaining INTEGER, lastRequest INTEGER, expiresAt INTEGER, createdAt INTEGER NOT NULL,
 updatedAt INTEGER NOT NULL, permissions TEXT, metadata TEXT,
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(referenceId) IN ('text','null') AND length(CAST(referenceId AS BLOB))=36
   AND referenceId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(referenceId,'-',''))=32 AND replace(referenceId,'-','') NOT GLOB '*[^0-9a-f]*')
);
-- plugin api-key
CREATE INDEX key_reference ON apikey(configId,referenceId);
