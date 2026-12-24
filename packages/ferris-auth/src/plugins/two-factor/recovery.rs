use super::*;

fn seal(auth: &Auth, user: &str, codes: &[String]) -> AuthResult<String> {
    let keys = auth.identity.advanced()?.keys.as_ref().ok_or_else(denied)?;
    let data = Zeroizing::new(serde_json::to_vec(codes).map_err(unavailable)?);
    let blob = keys
        .seal(Store::Recovery, user, &data)
        .map_err(unavailable)?;
    String::from_utf8(blob).map_err(unavailable)
}

fn open(auth: &Auth, user: &str, saved: &str) -> AuthResult<Zeroizing<Vec<String>>> {
    let keys = auth.identity.advanced()?.keys.as_ref().ok_or_else(denied)?;
    let data = keys
        .open(Store::Recovery, user, saved.as_bytes())
        .map_err(unavailable)?;
    serde_json::from_slice(&data)
        .map(Zeroizing::new)
        .map_err(unavailable)
}

pub(super) fn issue(auth: &Auth, user: &str, encrypted: bool) -> AuthResult<(Vec<String>, String)> {
    if !encrypted {
        let codes: Vec<_> = (0..5).map(|_| random_token()).collect();
        let hashes: Vec<_> = codes.iter().map(|v| digest(v)).collect();
        return Ok((codes, json!(hashes).to_string()));
    }
    let mut codes = vec![];
    while codes.len() < 10 {
        let mut code = random_chars(
            b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
            10,
        )?;
        code.insert(5, '-');
        if !codes.contains(&code) {
            codes.push(code);
        }
    }
    let stored = seal(auth, user, &codes)?;
    Ok((codes, stored))
}

// Digest-only arrays remain consumable and must never be displayed.
pub(super) fn consume(
    auth: &Auth,
    user: &str,
    saved: &str,
    code: &str,
) -> AuthResult<Option<String>> {
    let hashed = saved.trim_start().starts_with('[');
    let mut codes: Zeroizing<Vec<String>> = if hashed {
        Zeroizing::new(serde_json::from_str(saved).map_err(unavailable)?)
    } else {
        open(auth, user, saved)?
    };
    let target = digest(code);
    let count = codes.len();
    if hashed {
        codes.retain(|item| item != &target);
    } else {
        codes.retain(|item| digest(item) != target);
    }
    if count == codes.len() {
        return Ok(None);
    }
    if hashed {
        return Ok(Some(serde_json::to_string(&*codes).map_err(unavailable)?));
    }
    seal(auth, user, &codes).map(Some)
}

impl Auth {
    /// Internal only. Derive the owner from the live session, never a request body.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(in crate::auth) async fn view_backup_codes(
        &self,
        h: &HeaderMap,
        password: String,
    ) -> AuthResult<Value> {
        let (tx, s) = access::checked(self, h, password).await?;
        if !s.user.two_factor_enabled {
            return Err(denied());
        }
        let user = &s.user.id;
        let (_, saved, _) = load::record(self, &tx, user, now_millis(), None).await?;
        if saved.trim_start().starts_with('[') {
            return Err(bad());
        }
        let codes = open(self, user, &saved)?;
        tx.commit().await.map_err(unavailable)?;
        Ok(json!({"status":true,"backupCodes":&*codes}))
    }
}
