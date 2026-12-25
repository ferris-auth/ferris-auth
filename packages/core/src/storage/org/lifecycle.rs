pub enum Change<'a> {
    Active(&'a str,&'a str,&'a str,i64),
    TeamHint(&'a str, &'a str, &'a str, i64),
    ClearTeamHint(&'a str),
    Choose(&'a str,&'a str,&'a str,Option<&'a str>,i64),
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
