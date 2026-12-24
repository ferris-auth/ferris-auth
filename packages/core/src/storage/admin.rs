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
pub enum Op<'a> {
    Users(&'a Plan),
    Count(&'a Plan),
    Sessions(&'a str, bool),
    Profile(&'a str,&'a str,Option<&'a str>,i64),
    Password(&'a str,&'a str,i64),
    SetRole(&'a str, &'a str, i64),
    Ban(&'a str, Option<&'a str>, Option<i64>, i64),
    RevokeUser(&'a str),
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
