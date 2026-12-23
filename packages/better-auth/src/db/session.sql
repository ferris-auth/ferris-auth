CREATE TABLE session (
    id TEXT NOT NULL PRIMARY KEY,
    userId TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
    token TEXT NOT NULL UNIQUE,
    expiresAt INTEGER NOT NULL,
    impersonatedBy TEXT, -- requires admin
    activeOrganizationId TEXT NOT NULL, -- requires organization
    activeTeamId TEXT, -- requires teams
    ipAddress TEXT,
    userAgent TEXT,
    createdAt INTEGER NOT NULL,
    updatedAt INTEGER NOT NULL,
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(userId) IN ('text','null') AND length(CAST(userId AS BLOB))=36
   AND userId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(userId,'-',''))=32 AND replace(userId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(impersonatedBy) IN ('text','null') AND length(CAST(impersonatedBy AS BLOB))=36 -- requires admin
   AND impersonatedBy GLOB '????????-????-7???-[89ab]???-????????????' -- requires admin
   AND length(replace(impersonatedBy,'-',''))=32 AND replace(impersonatedBy,'-','') NOT GLOB '*[^0-9a-f]*'), -- requires admin
 CHECK(typeof(activeOrganizationId) IN ('text','null') AND length(CAST(activeOrganizationId AS BLOB))=36 -- requires organization
   AND activeOrganizationId GLOB '????????-????-7???-[89ab]???-????????????' -- requires organization
   AND length(replace(activeOrganizationId,'-',''))=32 AND replace(activeOrganizationId,'-','') NOT GLOB '*[^0-9a-f]*'), -- requires organization
 CHECK(typeof(activeTeamId) IN ('text','null') AND length(CAST(activeTeamId AS BLOB))=36 -- requires teams
   AND activeTeamId GLOB '????????-????-7???-[89ab]???-????????????' -- requires teams
   AND length(replace(activeTeamId,'-',''))=32 AND replace(activeTeamId,'-','') NOT GLOB '*[^0-9a-f]*'), -- requires teams
);
CREATE INDEX session_userId ON session(userId);
CREATE INDEX session_expiresAt ON session(expiresAt);

CREATE TABLE verification (
    id TEXT NOT NULL PRIMARY KEY,
    identifier TEXT NOT NULL,
    value TEXT NOT NULL,
    expiresAt INTEGER NOT NULL,
    createdAt INTEGER NOT NULL,
    updatedAt INTEGER NOT NULL,
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
);
CREATE INDEX verification_identifier ON verification(identifier);
