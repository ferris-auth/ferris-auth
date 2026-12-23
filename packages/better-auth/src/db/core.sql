CREATE TABLE user (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE COLLATE NOCASE,
    emailVerified INTEGER NOT NULL DEFAULT 0,
    image TEXT,
    createdAt INTEGER NOT NULL,
    updatedAt INTEGER NOT NULL,
    role TEXT NOT NULL DEFAULT 'user' CHECK(role IN ('user','admin','superadmin','virtual')), -- requires admin
    username TEXT UNIQUE COLLATE NOCASE, -- requires username
    displayUsername TEXT, -- requires username
    banned INTEGER NOT NULL DEFAULT 0, -- requires admin
    banReason TEXT, -- requires admin
    banExpires INTEGER, -- requires admin
    twoFactorEnabled INTEGER NOT NULL DEFAULT 0, -- requires two-factor
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*')
);

CREATE TABLE account (
    id TEXT NOT NULL PRIMARY KEY,
    userId TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
    accountId TEXT NOT NULL,
    providerId TEXT NOT NULL,
    accessToken TEXT,
    refreshToken TEXT,
    accessTokenExpiresAt INTEGER,
    refreshTokenExpiresAt INTEGER,
    scope TEXT,
    idToken TEXT,
    password TEXT,
    createdAt INTEGER NOT NULL,
    updatedAt INTEGER NOT NULL,
    UNIQUE (providerId, accountId),
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(userId) IN ('text','null') AND length(CAST(userId AS BLOB))=36
   AND userId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(userId,'-',''))=32 AND replace(userId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(providerId!='credential' OR (accountId=userId AND typeof(accountId) IN ('text','null') AND length(CAST(accountId AS BLOB))=36
   AND accountId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(accountId,'-',''))=32 AND replace(accountId,'-','') NOT GLOB '*[^0-9a-f]*'))
);
CREATE INDEX account_userId ON account(userId);
