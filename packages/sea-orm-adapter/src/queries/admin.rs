use auth_core::storage::admin::{FIELDS, Op};
use sea_orm::{
    DbBackend, Statement,
    sea_query::{Expr, ExprTrait, Func, LikeExpr, Order, Query},
};

pub fn build(db: DbBackend, op: Op<'_>) -> Statement {
    let mut q = Query::select();
    q.from("auth_user");
    let p = match op {
        Op::Users(p) => {
            q.columns(FIELDS);
            if let Some((field, desc)) = p.sort {
                q.order_by(field.column(), if desc { Order::Desc } else { Order::Asc });
            }
            let tie = if db == DbBackend::Sqlite {
                "rowid"
            } else {
                "id"
            };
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
