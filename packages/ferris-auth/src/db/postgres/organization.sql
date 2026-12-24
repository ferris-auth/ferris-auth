CREATE TABLE organization (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 name text NOT NULL,
 slug text NOT NULL UNIQUE,
 logo text,
 metadata text,
 "createdAt" bigint NOT NULL
);
-- next
CREATE TABLE invitation (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 email text NOT NULL,
 "inviterId" text NOT NULL REFERENCES "user",
 "organizationId" text NOT NULL REFERENCES organization ON DELETE CASCADE,
 "teamId" text CHECK (auth_v7("teamId")), -- requires teams
 role text,
 status text NOT NULL DEFAULT 'pending',
 "createdAt" bigint NOT NULL,
 "expiresAt" bigint NOT NULL
);
-- next
CREATE TABLE member (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 "userId" text NOT NULL REFERENCES "user" ON DELETE CASCADE,
 "organizationId" text NOT NULL REFERENCES organization ON DELETE CASCADE,
 role text NOT NULL DEFAULT 'member' CHECK (role IN ('owner','admin','member')),
 "createdAt" bigint NOT NULL,
 UNIQUE ("organizationId","userId")
);
-- next
CREATE INDEX member_user ON member ("userId");
-- next
CREATE FUNCTION auth_immutable() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
 RAISE EXCEPTION 'Immutable identity or scope' USING ERRCODE='23514';
END $$;
