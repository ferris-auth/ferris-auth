pub struct Registration<'a> {
    pub id: &'a str,
    pub user: &'a str,
    pub key: &'a str,
    pub credential: &'a str,
    pub counter: i64,
    pub device: &'a str,
    pub backed: bool,
    pub now: i64,
    pub session: &'a str,
}
pub enum Op<'a> {
    User(&'a str, i64),
    Load(&'a str),
    Add(Registration<'a>),
    List(&'a str),
    Revoke(&'a str, &'a str),
    Advance {
        key: &'a str,
        counter: i64,
        backed: bool,
        user: &'a str,
        credential: &'a str,
    },
    Prune(i64),
    Start(&'a str, &'a str, i64, i64),
    Take(&'a str, i64),
}
