pub enum Action<'a> {
    Delete(&'a str),
    Accounts(&'a str),
    Username(&'a str, Option<&'a str>, Option<&'a str>),
    Member(&'a str, &'a str),
    Start {
        id: &'a str,
        token: &'a str,
        actor: &'a str,
        target: &'a str,
        org: &'a str,
        now: i64,
        expires: i64,
    },
    View(&'a str, &'a str, &'a str, i64),
}
