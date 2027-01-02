pub mod actions;
#[derive(Clone, Copy)]
pub enum Field {
    Name,
    Email,
    Id,
    Role,
    Username,
    DisplayUsername,
    CreatedAt,
    UpdatedAt,
    Banned,
    EmailVerified,
}

impl Field {
    pub fn column(self) -> &'static str {
        use Field::*;
        match self {
            Name => "name",
            Email => "email",
            Id => "id",
            Role => "role",
            Username => "username",
            DisplayUsername => "displayUsername",
            CreatedAt => "createdAt",
            UpdatedAt => "updatedAt",
            Banned => "banned",
            EmailVerified => "emailVerified",
        }
    }
}

pub const FIELDS: [&str; 14] = [
    "id",
    "name",
    "email",
    "emailVerified",
    "image",
    "createdAt",
    "updatedAt",
    "username",
    "displayUsername",
    "role",
    "banned",
    "banReason",
    "banExpires",
    "twoFactorEnabled",
];

#[derive(Default)]
pub struct Plan {
    pub search: Option<(Field, String)>,
    pub filter: Option<(Field, bool, String)>,
    pub sort: Option<(Field, bool)>,
    pub limit: usize,
    pub offset: usize,
}
pub struct NewUser<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub email: &'a str,
    pub role: &'a str,
    pub username: Option<&'a str>,
    pub display: Option<&'a str>,
    pub now: i64,
}

pub enum Op<'a> {
    Action(actions::Action<'a>),
    Create(NewUser<'a>),
    Username(&'a str, Option<&'a str>, Option<&'a str>, i64),
    Users(&'a Plan),
    Count(&'a Plan),
    Sessions(&'a str, bool),
    Profile(&'a str,&'a str,Option<&'a str>,i64),
    Password(&'a str,&'a str,i64),
    SetRole(&'a str, &'a str, i64),
    Ban(&'a str, Option<&'a str>, Option<i64>, i64),
    ClearExpiredBan(&'a str, i64),
    RevokeUser(&'a str),
    OwnedSession(&'a str, &'a str, bool),
    RevokeOwned(&'a str, &'a str, bool),
    RevokeActiveOthers(&'a str, &'a str, i64),
    RevokeId(&'a str),
}

pub const SESSION_FIELDS: [&str; 9] = [
    "id",
    "userId",
    "createdAt",
    "updatedAt",
    "expiresAt",
    "ipAddress",
    "userAgent",
    "impersonatedBy",
    "activeOrganizationId",
];
