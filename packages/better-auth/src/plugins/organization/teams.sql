-- plugin teams
CREATE TABLE team(
 id TEXT NOT NULL PRIMARY KEY,
 organizationId TEXT NOT NULL REFERENCES organization(id) ON DELETE CASCADE,
 name TEXT NOT NULL COLLATE NOCASE CHECK(length(trim(name)) BETWEEN 1 AND 64),
 createdAt INTEGER NOT NULL, updatedAt INTEGER NOT NULL,
 memberCount INTEGER NOT NULL DEFAULT 0 CHECK(memberCount>=0),
 UNIQUE(organizationId,name),
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(organizationId) IN ('text','null') AND length(CAST(organizationId AS BLOB))=36
   AND organizationId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(organizationId,'-',''))=32 AND replace(organizationId,'-','') NOT GLOB '*[^0-9a-f]*')
);
CREATE TABLE teamMember(
 id TEXT NOT NULL PRIMARY KEY,
 teamId TEXT NOT NULL REFERENCES team(id) ON DELETE CASCADE,
 userId TEXT NOT NULL REFERENCES user(id) ON DELETE CASCADE,
 createdAt INTEGER NOT NULL,
 membershipKey TEXT UNIQUE,
 UNIQUE(teamId,userId),
 CHECK(typeof(id) IN ('text','null') AND length(CAST(id AS BLOB))=36
   AND id GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(id,'-',''))=32 AND replace(id,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(teamId) IN ('text','null') AND length(CAST(teamId AS BLOB))=36
   AND teamId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(teamId,'-',''))=32 AND replace(teamId,'-','') NOT GLOB '*[^0-9a-f]*'),
 CHECK(typeof(userId) IN ('text','null') AND length(CAST(userId AS BLOB))=36
   AND userId GLOB '????????-????-7???-[89ab]???-????????????'
   AND length(replace(userId,'-',''))=32 AND replace(userId,'-','') NOT GLOB '*[^0-9a-f]*')
);
CREATE INDEX team_member_user ON teamMember(userId);
