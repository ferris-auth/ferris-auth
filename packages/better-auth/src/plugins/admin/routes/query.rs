use axum::{extract::Query, http::Uri};
use std::collections::HashMap;

pub(super) struct Plan {
    pub predicate: String,
    pub values: Vec<String>,
    pub sort: String,
    pub limit: usize,
    pub offset: usize,
}
fn column(name: &str) -> Option<&str> {
    match name {
        "name" | "email" | "id" | "role" | "username" | "displayUsername" => Some(name),
        _ => None,
    }
}
fn number(value: Option<&str>, max: usize) -> Option<usize> {
    let Some(raw) = value else { return Some(0) };
    if !raw.bytes().all(|x| x.is_ascii_digit()) {
        return None;
    }
    raw.parse().ok().filter(|n| *n <= max)
}
pub(super) fn parse(uri: &Uri, one: bool) -> Option<Plan> {
    if uri.query().unwrap_or("").len() > 2048 {
        return None;
    }
    let pairs = Query::<Vec<(String, String)>>::try_from_uri(uri).ok()?.0;
    let mut m = HashMap::new();
    for (k, v) in &pairs {
        if v.len() > 256 || v.contains(['\0', '�']) || m.insert(k.as_str(), v.as_str()).is_some()
        {
            return None;
        }
    }
    let mut plan = Plan {
        predicate: "1".into(),
        values: vec![],
        sort: "rowid".into(),
        limit: 0,
        offset: 0,
    };
    if one {
        let id = m.remove("id")?;
        if !m.is_empty() || id.is_empty() {
            return None;
        }
        plan.values.push(id.into());
        plan.predicate = "id=?".into();
        return Some(plan);
    }
    if let Some(search) = m.remove("searchValue") {
        let field = match m.remove("searchField").unwrap_or("email") {
            "name" => "name",
            "email" => "email",
            _ => return None,
        };
        let escaped = search
            .replace('!', "!!")
            .replace('%', "!%")
            .replace('_', "!_");
        let pat = match m.remove("searchOperator").unwrap_or("contains") {
            "contains" => format!("%{escaped}%"),
            "starts_with" => format!("{escaped}%"),
            "ends_with" => format!("%{escaped}"),
            _ => return None,
        };
        plan.predicate = format!("{field} LIKE ? ESCAPE '!'");
        plan.values.push(pat);
    }
    if let Some(v) = m.remove("filterValue") {
        let field = column(m.remove("filterField").unwrap_or("email"))?;
        let op = match m.remove("filterOperator").unwrap_or("eq") {
            "eq" => "=",
            "ne" => "<>",
            _ => return None,
        };
        plan.predicate.push_str(&format!(" AND {field} {op} ?"));
        plan.values.push(v.into());
    }
    if let Some(sort) = m.remove("sortBy") {
        let field = match sort {
            "createdAt" | "updatedAt" | "banned" | "emailVerified" => sort,
            _ => column(sort)?,
        };
        let dir = match m.remove("sortDirection").unwrap_or("asc") {
            "asc" => "ASC",
            "desc" => "DESC",
            _ => return None,
        };
        plan.sort = format!("{field} {dir},rowid");
    }
    plan.limit = number(m.remove("limit"), 100)?;
    plan.offset = number(m.remove("offset"), 1_000_000)?;
    if plan.offset > 0 && plan.limit == 0 {
        return None;
    }
    m.is_empty().then_some(plan)
}
