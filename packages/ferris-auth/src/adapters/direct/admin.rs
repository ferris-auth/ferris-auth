mod actions;
use auth_core::storage::admin::{FIELDS, Op};
use libsql::{Result, Value, params};

pub(crate) fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    let (plan, fields) = match op {
        Op::Action(a) => return actions::build(a),
        Op::Create(r) => {
            return bind!(
                "INSERT INTO user(id,name,email,emailVerified,role,createdAt,updatedAt,username,displayUsername)
                VALUES(?,?,?,0,?,?,?,?,?)",
                r.id,r.name,r.email,r.role,r.now,r.now,r.username,r.display
            );
        }
        Op::Username(id, name, display, now) => {
            return bind!(
                "UPDATE user SET username=coalesce(?,username),
                 displayUsername=coalesce(?,displayUsername),updatedAt=?
                 WHERE id=? AND role IN ('user','admin','superadmin')",
                name, display, now, id
            );
        }
        Op::Profile(id,name,image,now) => {
            return bind!(
                "UPDATE user SET name=?,image=?,updatedAt=? WHERE id=? AND role IN ('user','admin','superadmin')",
                name,image,now,id
            );
        }
        Op::Password(id,hash,now) => {
            return bind!(
                "UPDATE account SET password=?,updatedAt=? WHERE userId=? AND accountId=? AND providerId='credential'",
                hash,now,id,id
            );
        }
        Op::SetRole(id, role, now) => {
            return bind!(
                "UPDATE user SET role=?,updatedAt=? WHERE id=? AND role IN ('user','admin','superadmin')",
                role,
                now,
                id
            );
        }
        Op::Ban(id, reason, until, now) => {
            return bind!(
                "UPDATE user SET banned=?,banReason=?,banExpires=?,updatedAt=? WHERE id=? AND role IN ('user','admin','superadmin')",
                reason.is_some() as i64,
                reason,
                until,
                now,
                id
            );
        }
        Op::ClearExpiredBan(id, now) => return actions::expire_ban(id, now),
        Op::Sessions(id, teams) => {
            let cols = auth_core::storage::admin::SESSION_FIELDS.join(",");
            let team = if teams { ",activeTeamId" } else { "" };
            return Ok((
                format!("SELECT {cols}{team} FROM session WHERE userId=? ORDER BY id"),
                vec![Value::Text(id.into())],
            ));
        }
        Op::RevokeUser(id) | Op::RevokeId(id) => {
            let key = if matches!(op, Op::RevokeUser(_)) {
                "userId"
            } else {
                "id"
            };
            return Ok((
                format!("DELETE FROM session WHERE {key}=?"),
                vec![Value::Text(id.into())],
            ));
        }
        Op::Users(p) => (p, FIELDS.join(",")),
        Op::Count(p) => (p, "count(*)".into()),
    };
    let mut s = format!("SELECT {fields} FROM auth_user WHERE 1");
    let mut args = Vec::new();
    if let Some((field, v)) = &plan.search {
        s.push_str(&format!(" AND {} LIKE ? ESCAPE '!'", field.column()));
        args.push(Value::Text(v.clone()));
    }
    if let Some((field, ne, v)) = &plan.filter {
        let cmp = if *ne { "<>" } else { "=" };
        s.push_str(&format!(" AND {} {cmp} ?", field.column()));
        args.push(Value::Text(v.clone()));
    }
    if matches!(op, Op::Users(_)) {
        s.push_str(" ORDER BY ");
        if let Some((field, desc)) = plan.sort {
            let dir = if desc { "DESC" } else { "ASC" };
            s.push_str(&format!("{} {dir},", field.column()));
        }
        s.push_str("rowid");
        if plan.limit > 0 {
            s.push_str(" LIMIT ? OFFSET ?");
            args.push(Value::Integer(plan.limit as i64));
            args.push(Value::Integer(plan.offset as i64));
        }
    }
    Ok((s, args))
}
