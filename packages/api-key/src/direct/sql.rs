pub(super) const ACTOR: &str = "SELECT s.userId, s.activeOrganizationId FROM eligible_session s JOIN user u ON u.id=s.userId WHERE s.id=? AND s.expiresAt>?2 AND s.allowedFrom<=?2 AND u.role IN ('user','admin','superadmin')";
pub(super) const ROLE: &str = "SELECT role FROM member WHERE userId=? AND organizationId=?";
pub(super) const CREATE: &str = "INSERT INTO apikey(id,configId,name,start,referenceId,key,enabled,expiresAt, createdAt,updatedAt,permissions,rateLimitEnabled,rateLimitMax,rateLimitTimeWindow,requestCount) VALUES(?,?,?,?,?,?,1,?,?,?,?,1,10,86400000,0)";
pub(super) const SCOPE: &str = "INSERT INTO key_scope(keyId,organizationId,issuerId) VALUES(?,?,?)";
pub(super) const DELETE: &str = "DELETE FROM apikey WHERE id=? AND configId=? AND referenceId=? AND EXISTS(SELECT 1 FROM key_scope WHERE keyId=apikey.id AND organizationId=? AND (apikey.configId='organization' OR issuerId=?)) AND (configId='user' OR EXISTS( SELECT 1 FROM member WHERE organizationId=apikey.referenceId AND userId=? AND role='owner'))";
pub(super) const LIST: &str = "FROM apikey JOIN key_scope ON keyId=apikey.id WHERE configId=? AND referenceId=? AND organizationId=? AND (configId='organization' OR issuerId=?)";
pub(super) const OUTPUT: &str = "SELECT id,name,start,configId,referenceId,enabled,expiresAt, createdAt,updatedAt,requestCount,lastRequest,permissions,rateLimitEnabled, rateLimitTimeWindow,rateLimitMax,remaining FROM apikey WHERE id=?";
const CHECK: &str = "SELECT k.id,k.referenceId,k.enabled,k.expiresAt,k.permissions,k.requestCount, s.windowStart,k.remaining,k.refillInterval,k.refillAmount,k.lastRefillAt,k.createdAt";
const ISSUER: &str = "FROM apikey k JOIN key_scope s ON s.keyId=k.id JOIN user u ON u.id=s.issuerId JOIN member m ON m.userId=u.id AND m.organizationId=s.organizationId JOIN organization o ON o.id=m.organizationId";
const KEY_RULES: &str = "u.banned=0 AND u.role IN ('user','admin','superadmin') AND (k.remaining IS NULL OR typeof(k.remaining)='integer') AND k.rateLimitEnabled=1 AND k.rateLimitMax=10 AND k.rateLimitTimeWindow=86400000 AND ((k.configId='user' AND k.referenceId=u.id) OR (k.configId='organization' AND k.referenceId=o.id AND m.role='owner'))";

pub(super) fn check() -> String {
    format!("{CHECK} {}", authorized())
}

pub(super) fn purge_expired() -> String {
    format!(
        "DELETE FROM apikey WHERE id=? AND enabled=1 AND expiresAt<=?
                     AND EXISTS(SELECT 1 {} AND k.id=apikey.id)",
        authorized()
    )
}


fn authorized() -> String {
    format!("{ISSUER} WHERE k.key=? AND k.configId=? AND s.organizationId=? AND {KEY_RULES}")
}

pub(super) fn switch_manual(enable: bool) -> String {
    let provenance = if enable {
        " OR (enabled=0 AND EXISTS(SELECT 1 FROM key_manual_disable WHERE keyId=apikey.id))"
    } else {
        ""
    };
    format!("UPDATE apikey SET enabled=?,updatedAt=?
        WHERE id=? AND (enabled=1{provenance}) AND expiresAt>?
          AND EXISTS(SELECT 1 {ISSUER} WHERE k.id=apikey.id AND {KEY_RULES})")
}
