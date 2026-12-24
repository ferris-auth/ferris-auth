pub enum Change<'a> {
    Edit {
        org: &'a str,
        name: &'a str,
        slug: &'a str,
        logo: Option<&'a str>,
        metadata: Option<&'a str>,
    },
    Delete(&'a str),
    AddMember {
        id: &'a str,
        org: &'a str,
        user: &'a str,
        role: &'a str,
        at: i64,
    },
    Size(&'a str),
}
