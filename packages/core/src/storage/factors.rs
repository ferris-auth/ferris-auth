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
    Disable(i64, &'a str),
    Remove(&'a str),
    ClearProofs(&'a str),
    Otp(Challenge<'a>),
}

pub enum Challenge<'a> {
    Prune(&'a str, i64),
    Clear(&'a str),
    Put {
        id: &'a str,
        key: &'a str,
        value: &'a str,
        expires: i64,
        now: i64,
    },
    Sent(&'a str, &'a str, &'a str, i64),
    Find(&'a str),
    Take(&'a str),
}
