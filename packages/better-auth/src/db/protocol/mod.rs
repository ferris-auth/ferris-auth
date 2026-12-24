//! Native tables generated from pinned plugin migrations. PostgreSQL
//! mirrors the existing text UUID and integer timestamp transport.
mod ids;
pub(crate) fn extend(out: &mut Vec<String>, p: &auth_core::Registry, pg: bool) {
    let mut append = |sqlite: &str, postgres: &str| {
        if pg {
            out.extend(postgres.split("-- next\n").map(str::to_owned));
        } else {
            out.push(sqlite.to_owned());
        }
    };
    if p.has("jwt") {
        append(include_str!("jwt.sql"), include_str!("pg-jwt.sql"));
    }
    if p.has("oauth-provider") {
        append(include_str!("clients.sql"), include_str!("pg-clients.sql"));
        append(include_str!("tokens.sql"), include_str!("pg-tokens.sql"));
        append(include_str!("indexes.sql"), include_str!("pg-indexes.sql"));
    }
    if !pg && p.has("jwt") {
        out.push(ids::guards(p));
    }
}
