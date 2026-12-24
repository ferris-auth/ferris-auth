-- table user
NEW.role IS NULL OR NEW.role NOT IN ('user','admin','superadmin','virtual')
            OR EXISTS(SELECT 1 FROM user WHERE id<>NEW.id AND
            (email=NEW.email COLLATE NOCASE OR username=NEW.username COLLATE NOCASE))
-- table session userId impersonatedBy activeOrganizationId activeTeamId
NEW.activeOrganizationId IS NULL
-- table account userId
(NEW.providerId='credential' AND NEW.accountId<>NEW.userId)
            OR EXISTS(SELECT 1 FROM account WHERE id<>NEW.id AND
            providerId=NEW.providerId AND accountId=NEW.accountId)
-- table verification

-- table organization

-- table member organizationId userId
NEW.role NOT IN ('owner','admin','member')
            OR EXISTS(SELECT 1 FROM member WHERE id<>NEW.id
            AND organizationId=NEW.organizationId AND userId=NEW.userId)
-- table invitation organizationId inviterId teamId

-- table team organizationId
length(trim(NEW.name)) NOT BETWEEN 1 AND 64
            OR NEW.updatedAt IS NULL OR NEW.memberCount<0
-- table teamMember teamId userId
NEW.createdAt IS NULL OR EXISTS(
            SELECT 1 FROM teamMember WHERE teamId=NEW.teamId AND userId=NEW.userId
            AND id<>NEW.id AND (membershipKey IS NULL OR membershipKey IS NOT NEW.membershipKey))
-- table twoFactor userId
NEW.verified IS NULL OR NEW.failedVerificationCount IS NULL
            OR EXISTS(SELECT 1 FROM twoFactor WHERE id<>NEW.id AND userId=NEW.userId)
-- table passkey userId
NEW.counter NOT BETWEEN 0 AND 4294967295 OR NEW.createdAt IS NULL
            OR EXISTS(SELECT 1 FROM passkey WHERE id<>NEW.id AND credentialID=NEW.credentialID)
-- table apikey referenceId
NEW.enabled IS NULL OR NEW.rateLimitEnabled IS NULL
            OR NEW.requestCount IS NULL OR EXISTS(SELECT 1 FROM apikey WHERE id<>NEW.id AND key=NEW.key)
