use super::*;
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in crate::auth::sign_in) struct Input {
    name: String,
    email: String,
    pub password: String,
    username: Option<String>,
    display_username: Option<String>,
    turnstile: Option<String>,
}

pub(super) struct Profile {
    pub id: String,
    pub name: String,
    pub email: String,
    pub username: Option<String>,
    pub display: Option<String>,
    pub now: i64,
}

impl Input {
    pub(super) fn validate(
        self,
        username_options: Option<UsernameWriteOptions>,
        display_options: Option<UsernameDisplayOptions>,
    ) -> Result<(Profile, Option<String>), Response> {
        if self.name.trim().is_empty()
            || self.name.len() > 256
            || self.name.chars().any(char::is_control)
        {
            return Err(write::invalid());
        }
        let Some(email) = credentials::normalize_email(&self.email).filter(|email| {
            email
                .split_once('@')
                .is_some_and(|(_, domain)| domain.contains('.'))
        }) else {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "INVALID_EMAIL",
                "Invalid email",
            ));
        };
        let (raw_name, username) = if let Some(raw) = self.username.as_deref() {
            (Some(raw), Some(write::username(raw, username_options)?))
        } else {
            let inferred = self.display_username.as_deref().and_then(|raw| {
                write::username(raw, username_options)
                    .ok()
                    .map(|name| (raw, name))
            });
            match inferred {
                Some((raw, name)) => (Some(raw), Some(name)),
                None => (None, None),
            }
        };
        let raw_display = self.display_username.as_deref();
        let display = raw_display
            .map(|value| write::display(value, display_options))
            .transpose()?;
        let display = if let Some(raw) = raw_name.filter(|_| raw_display.is_none_or(str::is_empty))
        {
            Some(write::normalized_display(raw, display_options)?)
        } else {
            display
        };
        Ok((
            Profile {
                id: Uuid::now_v7().to_string(),
                name: self.name,
                email,
                username,
                display,
                now: crate::auth::now_millis(),
            },
            self.turnstile,
        ))
    }
}

impl Profile {
    // Both the inserted user and duplicate-email response use the same public projection.
    pub(super) fn response(&self) -> Value {
        let now = chrono::DateTime::from_timestamp_millis(self.now)
            .expect("current date")
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        json!({"token":null,"user":{
            "id":self.id,"name":self.name,"email":self.email,"emailVerified":false,
            "createdAt":now,"updatedAt":now,"image":null,"username":self.username,
            "displayUsername":self.display,"role":"user","banned":false,"banReason":null,
            "banExpires":null,"phoneNumber":null,"phoneNumberVerified":false,
            "twoFactorEnabled":false
        }})
    }
}
