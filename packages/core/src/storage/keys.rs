// All references originate on the server. Digests must never be logged.
pub struct NewKey<'a> {
    pub id: &'a str,
    pub config: &'a str,
    pub name: &'a str,
    pub start: &'a str,
    pub reference: &'a str,
    pub digest: &'a str,
    pub expires: i64,
    pub now: i64,
    pub permissions: &'a str,
}
#[derive(Clone, Copy)]
pub struct KeyList<'a> {
    pub config: &'a str,
    pub reference: &'a str,
    pub organization: &'a str,
    pub user: &'a str,
}
#[derive(Clone, Copy)]
pub enum KeySort {
    Id,
    Name,
    CreatedAt,
    ExpiresAt,
    UpdatedAt,
    RequestCount,
    LastRequest,
    Remaining,
}
#[derive(Clone, Copy)]
pub struct KeyPage {
    pub sort: KeySort,
    pub descending: bool,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
pub enum Op<'a> {
    Actor(&'a str, i64),
    Role(&'a str, &'a str),
    Create(NewKey<'a>),
    Scope(&'a str, &'a str, &'a str),
    Owned(&'a str, &'a str, &'a str, &'a str, &'a str),
    Edit(&'a str, Option<&'a str>, bool, i64),
    SwitchManual { id: &'a str, enable: bool, at: i64 },
    MarkManual(&'a str),
    Expired(i64),
    PurgeExpired(&'a str, &'a str, &'a str, &'a str, i64),
    Output(&'a str),
    List(KeyList<'a>, KeyPage),
    Count(KeyList<'a>),
    Delete(&'a str, &'a str, &'a str, &'a str, &'a str),
    Check(&'a str, &'a str, &'a str),
    Inspect(&'a str),
    Configure {
        id: &'a str,
        metadata: Option<&'a str>,
        amount: Option<i64>,
        interval: Option<i64>,
        remaining: Option<i64>,
    },
    Refill {
        id: &'a str,
        amount: i64,
        interval: i64,
        last: Option<i64>,
        remaining: i64,
        now: i64,
    },
    Debit {
        next: i64,
        now: i64,
        id: &'a str,
        prior: i64,
        remaining: Option<i64>,
    },
}
