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
}
