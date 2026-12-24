CREATE TABLE user(id TEXT PRIMARY KEY, name, email, image, createdAt, updatedAt,
 role TEXT DEFAULT 'user', banned INTEGER DEFAULT 0, twoFactorEnabled INTEGER DEFAULT 0);
CREATE TABLE session(id TEXT PRIMARY KEY,userId,activeOrganizationId,activeTeamId,
 token,createdAt,updatedAt,expiresAt INTEGER);
CREATE TABLE organization(id TEXT PRIMARY KEY, name,slug UNIQUE,createdAt,logo,metadata);
CREATE TABLE member(id TEXT PRIMARY KEY,userId,organizationId,role,createdAt,
 UNIQUE(organizationId,userId));
CREATE VIEW eligible_session AS SELECT s.*,0 AS allowedFrom FROM session s
 JOIN user u ON u.id=s.userId JOIN member m ON m.userId=u.id
 AND s.activeOrganizationId=m.organizationId
 WHERE u.role!='virtual' AND u.banned=0 AND u.twoFactorEnabled=0;
CREATE TABLE team(id TEXT PRIMARY KEY,organizationId,name,createdAt,updatedAt,
 memberCount INTEGER DEFAULT 0, UNIQUE(organizationId,name));
CREATE TABLE teamMember(id TEXT PRIMARY KEY,teamId,userId,membershipKey UNIQUE,
 createdAt, UNIQUE(teamId,userId));
CREATE TRIGGER count_add AFTER INSERT ON teamMember BEGIN
 UPDATE team SET memberCount=memberCount+1 WHERE id=NEW.teamId;
END;
CREATE TRIGGER count_remove AFTER DELETE ON teamMember BEGIN
 UPDATE team SET memberCount=memberCount-1 WHERE id=OLD.teamId;
END;
CREATE TABLE apikey(id TEXT PRIMARY KEY,configId,name,start,referenceId,key UNIQUE,
 enabled,expiresAt,createdAt,updatedAt,permissions,rateLimitEnabled,rateLimitMax,
 rateLimitTimeWindow,requestCount,remaining,lastRequest,refillInterval,refillAmount,lastRefillAt,metadata);
CREATE TABLE key_scope(keyId TEXT PRIMARY KEY,organizationId,issuerId,windowStart);
CREATE TRIGGER advance_window AFTER UPDATE OF lastRequest ON apikey
 WHEN NEW.requestCount=1 BEGIN
 UPDATE key_scope SET windowStart=NEW.lastRequest WHERE keyId=NEW.id;
END;
CREATE TRIGGER clear_keys AFTER DELETE ON apikey BEGIN
 DELETE FROM key_scope WHERE keyId=OLD.id;
END;
CREATE TRIGGER revoke AFTER DELETE ON member BEGIN
 UPDATE apikey SET enabled=0 WHERE id IN (SELECT keyId FROM key_scope
 WHERE issuerId=OLD.userId AND organizationId=OLD.organizationId);
END;
