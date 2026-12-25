/// Server-only TOTP helper. Pass raw bytes, not their Base32 representation.
/// The authenticator enforces its minimum key size. Do not expose as an HTTP route.
pub fn generate_totp(secret: &[u8]) -> std::io::Result<String> {
    let otp = totp_rs::Builder::new()
        .with_secret(secret.to_vec())
        .build()
        .map_err(|_| std::io::Error::other("Invalid TOTP secret"))?;
    Ok(otp.generate_current().to_string())
}

use ring::hmac;
use std::{future::Future, io, pin::Pin, sync::Arc};
use zeroize::Zeroizing;

type Delivery = Pin<Box<dyn Future<Output = io::Result<()>> + Send>>;
type Sender = dyn Fn(String, Zeroizing<String>) -> Delivery + Send + Sync;

/// Add with `router.layer(axum::Extension(options))` on a standalone router.
/// No delivery or recoverable storage is enabled by default. Enrollment always
/// requires an authenticator proof. TOTP steps and backup codes are single-use.
/// Successful verification keeps session tokens in HttpOnly cookies and returns
/// the current user. Viewing encrypted backup codes is internal and requires
/// the eligible session owner to supply their current password.
#[derive(Clone, Default)]
pub struct TwoFactorOptions {
    pub(crate) otp: Option<(hmac::Key, Arc<Sender>)>,
    pub(crate) recoverable: bool,
    pub(crate) login: Option<hmac::Key>,
    pub(crate) trust: bool,
}

impl TwoFactorOptions {
    /// The host resolves the current user's ID to a verified destination,
    /// throttles delivery and returns success only after sending the code.
    /// Use a stable, independent, high-entropy key across instances.
    pub fn with_otp<F, Fut>(mut self, key: &[u8; 32], send: F) -> io::Result<Self>
    where
        F: Fn(String, Zeroizing<String>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = io::Result<()>> + Send + 'static,
    {
        if *key == [0; 32] {
            return Err(io::Error::other("Invalid OTP key"));
        }
        self.otp = Some((
            hmac::Key::new(hmac::HMAC_SHA256, key),
            Arc::new(move |user, code| Box::pin(send(user, code))),
        ));
        Ok(self)
    }

    /// Require a separate challenge after password authentication on the
    /// standalone username route. Pass an independent stable random key.
    /// Pending challenges expire in ten minutes and require a current eligible
    /// account with the same credential. Five failed pending proofs lock the
    /// factor for five minutes. Trust requires host permission and an explicit
    /// request, lasts 30 days and rotates after trusted password sign-in.
    ///
    /// For backup verification, disableSession=true consumes the pending
    /// challenge and valid backup code without issuing a session or trust.
    /// Existing authenticated sessions remain active on verification.
    pub fn with_login_challenges(
        mut self,
        key: &[u8; 32],
        allow_trusted_devices: bool,
    ) -> io::Result<Self> {
        if *key == [0; 32] {
            return Err(io::Error::other("Invalid login challenge key"));
        }
        self.login = Some(hmac::Key::new(hmac::HMAC_SHA256, key));
        self.trust = allow_trusted_devices;
        Ok(self)
    }

    /// Seal newly issued backup codes with the factor keyring. Existing
    /// digest-only records stay one-way until password-checked rotation.
    pub fn with_encrypted_backup_codes(mut self) -> Self {
        self.recoverable = true;
        self
    }
}
