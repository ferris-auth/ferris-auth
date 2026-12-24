use super::*;

impl Auth {
    // Only called after successful password verification. Hosts opt into
    // the deferred challenge when exposing its completion routes.
    pub(in crate::auth) async fn login_challenge(
        &self,
        h: &HeaderMap,
        u: &User,
        hash: Option<String>,
        cfg: Option<Extension<TwoFactorOptions>>,
        opts: &Options,
    ) -> AuthResult<Option<Response>> {
        let Some(Extension(cfg)) =
            cfg.filter(|o| {
                o.login.is_some() && u.two_factor_enabled
                    && self.managed.is_none_or(|policy| policy.expose_management_routes)
            })
        else {
            return Ok(None);
        };
        let tx = access::begin(self).await?;
        let user = live(self, &tx, &u.id).await?;
        let hash = hash.ok_or_else(denied)?;
        if self
            .adapter
            .credential(&*tx, &u.id)
            .await
            .map_err(unavailable)?
            .as_ref()
            != Some(&hash)
        {
            return Err(denied());
        }
        let credential = digest(&hash);
        // A subsequent primary login replaces this browser's unfinished flow.
        if let Some(old) = record::find(self, &tx, &cfg, h, LOGIN).await? {
            record::take(self, &tx, &old).await?;
        }
        let r = if cfg.trust
            && let Some(ticket) = record::find(self, &tx, &cfg, h, DEVICE).await?
            && ticket.user == user.id
        {
            record::take(self, &tx, &ticket).await?;
            let cookie = record::mint(self, &tx, &cfg, &u.id, &credential, DEVICE, false).await?;
            let options = Options {
                transient: opts.transient,
                callback: opts.callback.clone(),
            };
            let mut r = create_session_on(&tx, h, user, self, options).await?;
            expire(h, &mut r, LOGIN);
            append(&mut r, cookie);
            r
        } else {
            if let Some(token) = session_digest(h) {
                self.adapter
                    .execute(&tx, Operation::Logout(&token))
                    .await
                    .map_err(unavailable)?;
            }
            let cookie =
                record::mint(self, &tx, &cfg, &u.id, &credential, LOGIN, opts.transient).await?;
            let mut methods = vec!["totp"];
            if cfg.otp.is_some() {
                methods.push("otp");
            }
            let mut r = with_session_cookie(
                Json(json!({"twoFactorRedirect":true,"twoFactorMethods":methods})),
                "",
                0,
            );
            expire(h, &mut r, DEVICE);
            append(&mut r, cookie);
            r
        };
        tx.commit().await.map_err(unavailable)?;
        Ok(Some(r))
    }
}
