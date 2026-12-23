CREATE TABLE invitation(
 id TEXT PRIMARY KEY NOT NULL, email TEXT NOT NULL, inviterId TEXT NOT NULL REFERENCES user(id),
 organizationId TEXT NOT NULL REFERENCES organization(id) ON DELETE CASCADE,
 teamId TEXT, -- requires teams
 role TEXT, status TEXT NOT NULL DEFAULT 'pending', createdAt INTEGER NOT NULL, expiresAt INTEGER NOT NULL,
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(inviterId) IN ('text','null') AND length(CAST(inviterId AS BLOB))=36
   AND inviterId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(inviterId,'-',''))=32 AND replace(inviterId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(organizationId) IN ('text','null') AND length(CAST(organizationId AS BLOB))=36
   AND organizationId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(organizationId,'-',''))=32 AND replace(organizationId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(teamId) IN ('text','null') AND length(CAST(teamId AS BLOB))=36 -- requires teams
   AND teamId GLOB '????????-????-7???-[89ab]???-????????????' -- requires teams
   AND length(replace(teamId,'-',''))=32 AND replace(teamId,'-','') NOT GLOB '*[^0-9a-f]*') -- requires teams
);
CREATE TABLE organization(
 id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, slug TEXT NOT NULL UNIQUE,
 logo TEXT, metadata TEXT, createdAt INTEGER NOT NULL,
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*')
);
CREATE TABLE member(
 id TEXT PRIMARY KEY NOT NULL, userId TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
 organizationId TEXT NOT NULL REFERENCES organization(id) ON DELETE CASCADE,
 role TEXT NOT NULL DEFAULT 'member' CHECK(role IN ('owner','admin','member')), createdAt INTEGER NOT NULL, UNIQUE(organizationId,userId),
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(userId) IN ('text','null') AND length(CAST(userId AS BLOB))=36
   AND userId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(userId,'-',''))=32 AND replace(userId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(organizationId) IN ('text','null') AND length(CAST(organizationId AS BLOB))=36
   AND organizationId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(organizationId,'-',''))=32 AND replace(organizationId,'-','') NOT GLOB '*[^0-9a-f]*')
);
CREATE INDEX member_user ON member(userId);
