pub enum Op<'a> {
    Eligible(&'a str),
    Now,
    Charge {
        bucket: &'a [u8],
        at: i64,
        since: i64,
        cap: i64,
    },
    PruneRate(i64),
    PruneOtp(i64),
    Store {
        user: &'a str,
        id: &'a str,
        digest: &'a [u8],
        expires: i64,
    },
    Delete(&'a str),
    Sent(&'a str, i64),
    Load(&'a str),
    Attempt(&'a str),
}
