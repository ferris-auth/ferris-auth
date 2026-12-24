CREATE INDEX "oauthClient_userId_idx" on "oauthClient" ("userId");
-- next
CREATE INDEX "oauthClientResource_clientId_idx" on "oauthClientResource" ("clientId");
-- next
CREATE INDEX "oauthClientResource_resourceId_idx" on "oauthClientResource" ("resourceId");
-- next
CREATE INDEX "oauthRefreshToken_clientId_idx" on "oauthRefreshToken" ("clientId");
-- next
CREATE INDEX "oauthRefreshToken_sessionId_idx" on "oauthRefreshToken" ("sessionId");
-- next
CREATE INDEX "oauthRefreshToken_userId_idx" on "oauthRefreshToken" ("userId");
-- next
CREATE INDEX "oauthRefreshToken_authorizationCodeId_idx" on "oauthRefreshToken" ("authorizationCodeId");
-- next
CREATE INDEX "oauthAccessToken_clientId_idx" on "oauthAccessToken" ("clientId");
-- next
CREATE INDEX "oauthAccessToken_sessionId_idx" on "oauthAccessToken" ("sessionId");
-- next
CREATE INDEX "oauthAccessToken_userId_idx" on "oauthAccessToken" ("userId");
-- next
CREATE INDEX "oauthAccessToken_authorizationCodeId_idx" on "oauthAccessToken" ("authorizationCodeId");
-- next
CREATE INDEX "oauthAccessToken_refreshId_idx" on "oauthAccessToken" ("refreshId");
-- next
CREATE INDEX "oauthConsent_clientId_idx" on "oauthConsent" ("clientId");
-- next
CREATE INDEX "oauthConsent_userId_idx" on "oauthConsent" ("userId");
-- next
CREATE UNIQUE INDEX "oauthClientResource_clientId_resourceId_uidx" on "oauthClientResource" ("clientId", "resourceId");
