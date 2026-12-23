pub struct NewSession<'a> {
    pub id: &'a str,
    pub user: &'a str,
    pub digest: &'a str,
    pub expires: i64,
    pub agent: Option<&'a str>,
    pub now: i64,
    pub organization: &'a str,
    pub mfa: bool,
}

// Only server code constructs these. Do not derive Debug or Serialize.
pub enum Operation<'a> {
    Login(bool, &'a str, i64),
    ById(bool, &'a str, i64),
    Credential(&'a str),
    Preferred(&'a str),
    Lookup(bool, &'a str, i64),
    Issue(bool, NewSession<'a>),
    Expire(i64, Option<&'a str>),
    Logout(&'a str),
    RevokeOthers(&'a str, &'a str),
    Password {
        user: &'a str,
        keep: &'a str,
        old: &'a str,
        new: &'a str,
        now: i64,
    },
}
