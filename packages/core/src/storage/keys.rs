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
pub enum Op<'a> {
    Actor(&'a str, i64),
    Role(&'a str, &'a str),
    Create(NewKey<'a>),
    Scope(&'a str, &'a str, &'a str),
    Owned(&'a str, &'a str, &'a str, &'a str, &'a str),
    Edit(&'a str, Option<&'a str>, bool, i64),
    Expired(i64),
    Output(&'a str),
    List(&'a str, &'a str, &'a str, &'a str),
    Delete(&'a str, &'a str, &'a str, &'a str, &'a str),
    Check(&'a str, &'a str, &'a str),
    Debit {
        next: i64,
        now: i64,
        id: &'a str,
        prior: i64,
        remaining: Option<i64>,
    },
}
