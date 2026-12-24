/// Operations shared by standalone bootstrap and managed identity checks.
pub enum Op<'a> {
    Marker(&'a str),
    ReadMarkers,
    ReadUnselected {
        digest: &'a str,
        now: i64,
        teams: bool,
        factors: bool,
    },
    ChangeSelection {
        session: &'a str,
        user: &'a str,
        target: Option<&'a str>,
        at: i64,
    },
    SaveMarker(&'a str),
    Admin {
        id: &'a str,
        email: &'a str,
        name: &'a str,
        now: i64,
    },
    Credential {
        id: &'a str,
        user: &'a str,
        hash: &'a str,
        now: i64,
    },
    Organization(&'a str, i64),
    Owner {
        id: &'a str,
        user: &'a str,
        org: &'a str,
        now: i64,
    },
    Home(&'a str),
    Proof(&'a str, &'a str),
    Probe(Probe),
    LastLogin { method: &'a str, digest: &'a str, now: i64 },
}

#[derive(Clone, Copy)]
pub enum Probe {
    Identity,
    Session,
    Factors,
}
impl Probe {
    /// Fixed zero-row projections. Never read a user's credentials during startup.
    pub fn sources(self) -> &'static [(&'static str, &'static [&'static str])] {
        match self {
            Self::Identity => &[
                (
                    "user",
                    &[
                        "id",
                        "username",
                        "displayUsername",
                        "twoFactorEnabled",
                        "banned",
                        "banExpires",
                        "role",
                    ],
                ),
                (
                    "account",
                    &["userId", "password", "providerId", "accountId"],
                ),
            ],
            Self::Session => &[
                ("human_member", &["userId", "home"]),
                (
                    "eligible_session",
                    &[
                        "userId",
                        "home",
                        "allowedFrom",
                        "activeOrganizationId",
                        "expiresAt",
                        "token",
                    ],
                ),
            ],
            Self::Factors => &[
                ("factor_session", &["sessionId"]),
                ("twoFactor", &["secret", "backupCodes"]),
                ("factor_state", &["pendingSession"]),
                ("passkey", &["credentialID"]),
                ("verification", &["identifier"]),
            ],
        }
    }
}
