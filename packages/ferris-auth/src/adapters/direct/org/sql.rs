pub(super) const ACTOR: &str = "SELECT s.userId, s.activeOrganizationId FROM eligible_session s JOIN user u ON u.id=s.userId WHERE s.id=? AND s.expiresAt>?2 AND s.allowedFrom<=?2 AND u.role IN ('user','admin','superadmin')";
pub(super) const ROLE: &str = "SELECT role FROM member WHERE userId=? AND organizationId=?";
pub(super) const MEMBERS: &str = "SELECT m.id,m.userId,m.role,m.createdAt,u.name,u.email,u.image FROM member m JOIN user u ON m.userId=u.id WHERE m.organizationId=? AND (?=0 OR m.userId=?) ORDER BY m.id";
pub(super) const TEAM_MEMBERS: &str = "SELECT tm.id,tm.userId,tm.createdAt FROM teamMember tm JOIN team t ON tm.teamId=t.id JOIN member m ON m.userId=tm.userId AND m.organizationId=t.organizationId WHERE tm.teamId=? AND t.organizationId=?";
pub(super) const ORGANIZATIONS: &str = "SELECT o.id,o.name,o.slug,o.createdAt,o.logo,o.metadata FROM organization o JOIN member m ON m.organizationId=o.id WHERE m.userId=? ORDER BY o.id";
pub(super) const TARGET: &str = "SELECT m.userId,m.role,m.id,m.createdAt,u.name,u.email,u.image FROM member m JOIN user u ON u.id=m.userId WHERE m.organizationId=? AND ";
pub(super) const CLEAR_TEAMS: &str = "DELETE FROM teamMember WHERE userId=? AND teamId IN (SELECT id FROM team WHERE organizationId=?)";
pub(super) const CLEAR_SESSIONS: &str =
    "DELETE FROM session WHERE userId=? AND activeOrganizationId=?";
pub(super) const REMOVE: &str = "DELETE FROM member WHERE id=? AND organizationId=?";
pub(super) const OWNER: &str = "SELECT id FROM user WHERE id=? AND role IN ('user','admin','superadmin') AND coalesce(banned,0)=0";
pub(super) const SLUG: &str = "SELECT id FROM organization WHERE slug=?";
pub(super) const CREATE: &str = "INSERT INTO organization(id,name,slug,createdAt) VALUES(?,?,?,?)";
pub(super) const ADD_OWNER: &str =
    "INSERT INTO member(id,organizationId,userId,role,createdAt) VALUES(?,?,?,'owner',?)";
pub(super) const RENAME: &str =
    "UPDATE team SET name=?,updatedAt=? WHERE id=? AND organizationId=?";
pub(super) const CREATED: &str = "SELECT createdAt FROM team WHERE id=?";
pub(super) const MEMBER: &str = "SELECT id FROM member WHERE organizationId=? AND userId=?";
pub(super) const DROP_MEMBER: &str = "DELETE FROM teamMember WHERE teamId=? AND userId=?";
pub(super) const CLEAR_ACTIVE: &str = "UPDATE session SET activeTeamId=NULL WHERE userId=? AND activeTeamId=? AND activeOrganizationId=?";
pub(super) const NEW_TEAM: &str =
    "INSERT INTO team(id,organizationId,name,createdAt,updatedAt,memberCount) VALUES(?,?,?,?,?,0)";
pub(super) const ADD: &str = "INSERT INTO teamMember(id,teamId,userId,membershipKey,createdAt) VALUES(?,?,?,?,?) ON CONFLICT DO NOTHING";
pub(super) const MEMBERSHIP: &str =
    "SELECT id,createdAt FROM teamMember WHERE teamId=? AND userId=?";
pub(super) const TEAMS: &str =
    "SELECT id,name,createdAt,updatedAt,memberCount FROM team WHERE organizationId=? ORDER BY id";
pub(super) const TEAM: &str = "SELECT id FROM team WHERE id=? AND organizationId=?";
