use auth_core::storage::admin::{FIELDS, Op};
use libsql::{Result, Value};

pub(crate) fn build(op: Op<'_>) -> Result<(String, Vec<Value>)> {
    let (plan, fields) = match op {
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
