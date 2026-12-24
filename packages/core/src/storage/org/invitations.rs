pub struct Draft<'a> {
    pub id: &'a str,
    pub org: &'a str,
    pub inviter: &'a str,
    pub email: &'a str,
    pub role: &'a str,
    pub team: Option<&'a str>,
    pub at: i64,
    pub expires: i64,
}
pub enum Invitations<'a> {
    Recipient(&'a str),
    Tenant(&'a str),
    Inbox(&'a str, bool),
    One(&'a str, bool),
    InsertDraft(Draft<'a>),
    Resolve(&'a str, &'a str, &'a str),
    Extend(&'a str, &'a str, i64),
}
