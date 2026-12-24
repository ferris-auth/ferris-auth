pub enum Op<'a> {
    Enroll {
        id: &'a str,
        user: &'a str,
        secret: &'a [u8],
        codes: &'a str,
    },
    Pending(&'a str, &'a str, i64),
    Load(&'a str, i64, Option<&'a str>),
    Failure(i64, &'a str),
    Rotate(&'a str, &'a str),
    Advance(i64, &'a str),
    Verify(&'a str, &'a str),
    Session(&'a str, &'a str),
    Enable(i64, &'a str),
}
