-- Pin invoker functions to the trusted installation namespace and
-- leave temporary relations last. SET LOCAL expires at transaction end.
DO $$
BEGIN
 PERFORM pg_catalog.set_config('search_path',
   pg_catalog.format('%I, pg_temp', pg_catalog.current_schema()), true);
END $$;
-- next
CREATE FUNCTION auth_v7(v text) RETURNS boolean
 LANGUAGE sql IMMUTABLE STRICT PARALLEL SAFE
 RETURN v COLLATE "C" ~ '^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$';
-- next
CREATE TABLE "user" (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 name text NOT NULL,
 email text NOT NULL,
 "emailVerified" boolean NOT NULL DEFAULT false,
 image text,
 "createdAt" bigint NOT NULL,
 "updatedAt" bigint NOT NULL
 ,role text NOT NULL DEFAULT 'user' CHECK (role IN ('user','admin','superadmin','virtual')) -- requires admin
 ,username text -- requires username
 ,"displayUsername" text -- requires username
 ,banned boolean NOT NULL DEFAULT false -- requires admin
 ,"banReason" text -- requires admin
 ,"banExpires" bigint -- requires admin
 ,"twoFactorEnabled" boolean NOT NULL DEFAULT false -- requires two-factor
);
-- next
CREATE UNIQUE INDEX email_unique ON "user" (lower(email COLLATE "C"));
-- next
CREATE UNIQUE INDEX username_unique ON "user" (lower(username COLLATE "C")); -- requires username
-- next
CREATE TABLE account (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 "userId" text NOT NULL REFERENCES "user" ON DELETE CASCADE,
 "accountId" text NOT NULL,
 "providerId" text NOT NULL,
 "accessToken" text,
 "refreshToken" text,
 "accessTokenExpiresAt" bigint,
 "refreshTokenExpiresAt" bigint,
 scope text,
 "idToken" text,
 password text,
 "createdAt" bigint NOT NULL,
 "updatedAt" bigint NOT NULL,
 UNIQUE ("providerId","accountId"),
 CHECK ("providerId" <> 'credential' OR "accountId" = "userId")
);
-- next
CREATE INDEX account_user ON account ("userId");
-- next
CREATE TABLE session (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 "userId" text NOT NULL REFERENCES "user" ON DELETE CASCADE,
 token text NOT NULL UNIQUE,
 "expiresAt" bigint NOT NULL,
 "impersonatedBy" text CHECK (auth_v7("impersonatedBy")), -- requires admin
 "activeOrganizationId" text NOT NULL CHECK (auth_v7("activeOrganizationId")), -- requires organization
 "activeTeamId" text CHECK (auth_v7("activeTeamId")), -- requires teams
 "ipAddress" text,
 "userAgent" text,
 "createdAt" bigint NOT NULL,
 "updatedAt" bigint NOT NULL
 ,UNIQUE (id,"userId") -- requires two-factor
);
-- next
CREATE INDEX session_user_idx ON session ("userId");
-- next
CREATE INDEX session_expiry ON session ("expiresAt");
-- next
CREATE TABLE verification (
 id text PRIMARY KEY CHECK (auth_v7(id)),
 identifier text NOT NULL,
 value text NOT NULL,
 "expiresAt" bigint NOT NULL,
 "createdAt" bigint NOT NULL,
 "updatedAt" bigint NOT NULL
);
-- next
CREATE INDEX verification_identifier ON verification(identifier);
