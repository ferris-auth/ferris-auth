mod actions;
use auth_core::storage::admin::{FIELDS, Op};
use sea_orm::{
    DbBackend, Statement,
    sea_query::{Expr, ExprTrait, Func, LikeExpr, Order, Query},
};

mod create;
mod profile;
pub fn build(db: DbBackend, op: Op<'_>) -> Statement {
    let mut q = Query::select();
    q.from("auth_user");
    let p = match op {
        Op::Action(a) => return actions::build(db, a),
        Op::Create(row) => return create::insert(db,row),
        Op::Password(id, hash, now) => {
            return db.build(Query::update().table("account")
                .value("password",hash).value("updatedAt",now)
                .and_where(Expr::col("userId").eq(id))
                .and_where(Expr::col("accountId").eq(id))
                .and_where(Expr::col("providerId").eq("credential")));
        }
        Op::Username(id, name, display, now) => {
            return profile::username(db, id, name, display, now);
        }
        Op::Profile(id, _, _, _) | Op::SetRole(id, _, _) | Op::Ban(id, _, _, _) => {
            let mut update = Query::update();
            update
                .table("user")
                .and_where(Expr::col("id").eq(id))
                .and_where(Expr::col("role").is_in(["user", "admin", "superadmin"]));
            if let Op::Profile(_, name, image, now) = op {
                update.value("name",name).value("image",image).value("updatedAt",now);
            } else if let Op::SetRole(_, role, now) = op {
                update.value("role", role).value("updatedAt", now);
            } else if let Op::Ban(_, reason, until, now) = op {
                update
                    .value("banned", reason.is_some())
                    .value("banReason", reason)
                    .value("banExpires", until)
                    .value("updatedAt", now);
            }
            return db.build(&update);
        }
        Op::ClearExpiredBan(id, now) => return profile::expire_ban(db, id, now),
        Op::Sessions(id, teams) => {
            let mut sessions = Query::select();
            sessions.columns(auth_core::storage::admin::SESSION_FIELDS);
            if teams {
                sessions.column("activeTeamId");
            }
            return db.build(
                sessions
                    .from("session")
                    .and_where(Expr::col("userId").eq(id))
                    .order_by("id", Order::Asc),
            );
        }
        Op::RevokeUser(id) | Op::RevokeId(id) => {
            let key = if matches!(op, Op::RevokeUser(_)) {
                "userId"
            } else {
                "id"
            };
            return db.build(
                Query::delete()
                    .from_table("session")
                    .and_where(Expr::col(key).eq(id)),
            );
        }
        Op::Users(p) => {
            q.columns(FIELDS);
            if let Some((field, desc)) = p.sort {
                q.order_by(field.column(), if desc { Order::Desc } else { Order::Asc });
            }
            let tie = if db == DbBackend::Sqlite { "rowid" } else { "id" };
            q.order_by(tie, Order::Asc);
            if p.limit > 0 {
                q.limit(p.limit as u64).offset(p.offset as u64);
            }
            p
        }
        Op::Count(p) => {
            q.expr(Func::count(Expr::col("id")));
            p
        }
    };
    if let Some((field, pattern)) = &p.search {
        let like = LikeExpr::new(pattern.to_owned()).escape('!');
        q.and_where(Expr::col(field.column()).like(like));
    }
    if let Some((field, ne, v)) = &p.filter {
        let col = Expr::col(field.column());
        q.and_where(if *ne {
            col.ne(v.as_str())
        } else {
            col.eq(v.as_str())
        });
    }
    db.build(&q)
}
