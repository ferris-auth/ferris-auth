use super::*;
use crate::auth::session::lookup_on;

pub(super) fn uri(secret: &[u8], issuer: &str, email: &str) -> AuthResult<String> {
    let otp = totp_rs::Builder::new()
        .with_secret(secret.to_vec())
        .with_issuer(Some(issuer))
        .with_account_name(email)
        .build()
        .map_err(|_| bad())?;
    let uri = otp.to_url().map_err(|_| bad())?;
    Ok(uri)
}

pub(super) fn recovery() -> (Vec<String>, String) {
    let codes: Vec<_> = (0..5).map(|_| random_token()).collect();
    let hashes: Vec<_> = codes.iter().map(|v| digest(v)).collect();
    (codes, json!(hashes).to_string())
}

pub(super) async fn start(
    auth: &Auth,
    h: &HeaderMap,
    password: String,
    issuer: Option<&str>,
    legacy: bool,
) -> AuthResult<Json<Value>> {
    let s = recheck(auth, h, password).await?;
    if s.user.two_factor_enabled {
        return Err(bad());
    }
    let user = &s.user.id;
    let mut raw = Zeroizing::new([0u8; 20]);
    getrandom::fill(&mut *raw).map_err(unavailable)?;
    let mut enrollment = if legacy {
        json!({"secret":totp_rs::Secret::from(*raw).to_base32()})
    } else {
        json!({"method":"totp"})
    };
    if let Some(label) = issuer {
        let uri = uri(&*raw, label, &s.user.email)?;
        enrollment["totpURI"] = if legacy {
            uri
        } else {
            format!("{uri}&digits=6&period=30")
        }
        .into();
    }
    let encrypted = auth
        .identity
        .advanced()?
        .keys
        .as_ref()
        .ok_or_else(denied)?
        .seal(Store::Totp, user, &*raw)
        .map_err(unavailable)?;
    let (codes, hashes) = recovery();
    let db = auth.database.connect().map_err(unavailable)?;
    let tx = db
        .transaction_with_behavior(libsql::TransactionBehavior::Immediate)
        .await
        .map_err(unavailable)?;
    let result = async {
        let fresh = lookup_on(&tx, h, auth).await?.ok_or_else(denied)?;
        if fresh.session.id != s.session.id || fresh.user.two_factor_enabled || fresh.user.id != *user {
            return Err(denied());
        }
        let id = id();
        let insert = Op::Enroll {
            id: &id,
            user,
            secret: &encrypted,
            codes: &hashes,
        };
        let pending = Op::Pending(user, &s.session.id, now_millis() + 600000);
        for op in [insert, pending] {
            if auth
                .adapter
                .execute(&tx, Operation::Factors(op))
                .await
                .map_err(unavailable)?
                != 1
            {
                return Err(bad());
            }
        }
        Ok(())
    }
    .await;
    if let Err(error) = result {
        tx.rollback().await.map_err(unavailable)?;
        return Err(error);
    }
    tx.commit().await.map_err(unavailable)?;
    enrollment["backupCodes"] = json!(codes);
    Ok(Json(enrollment))
}
