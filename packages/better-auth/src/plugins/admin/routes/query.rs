use axum::{extract::Query, http::Uri};
use std::collections::HashMap;

use auth_core::storage::admin::{Field, Plan};
fn column(name: &str) -> Option<Field> {
    Some(match name {
        "name" => Field::Name,
        "email" => Field::Email,
        "id" => Field::Id,
        "role" => Field::Role,
        "username" => Field::Username,
        "displayUsername" => Field::DisplayUsername,
        _ => return None,
    })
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
    let mut plan = Plan::default();
    if one {
        let id = m.remove("id")?;
        if !m.is_empty() || id.is_empty() {
            return None;
        }
        plan.filter = Some((Field::Id, false, id.into()));
        return Some(plan);
    }
    if let Some(search) = m.remove("searchValue") {
        let field = match m.remove("searchField").unwrap_or("email") {
            "name" => Field::Name,
            "email" => Field::Email,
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
        plan.search = Some((field, pat));
    }
    if let Some(v) = m.remove("filterValue") {
        let field = column(m.remove("filterField").unwrap_or("email"))?;
        let op = match m.remove("filterOperator").unwrap_or("eq") {
            "eq" => false,
            "ne" => true,
            _ => return None,
        };
        plan.filter = Some((field, op, v.into()));
    }
    if let Some(sort) = m.remove("sortBy") {
        let field = match sort {
            "createdAt" => Field::CreatedAt,
            "updatedAt" => Field::UpdatedAt,
            "banned" => Field::Banned,
            "emailVerified" => Field::EmailVerified,
            _ => column(sort)?,
        };
        let dir = match m.remove("sortDirection").unwrap_or("asc") {
            "asc" => false,
            "desc" => true,
            _ => return None,
        };
        plan.sort = Some((field, dir));
    }
    plan.limit = number(m.remove("limit"), 100)?;
    plan.offset = number(m.remove("offset"), 1_000_000)?;
    if plan.offset > 0 && plan.limit == 0 {
        return None;
    }
    m.is_empty().then_some(plan)
}
