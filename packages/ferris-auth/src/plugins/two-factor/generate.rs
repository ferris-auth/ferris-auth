/// Server-only TOTP helper. Pass raw bytes, not their Base32 representation.
/// The authenticator enforces its minimum key size. Do not expose as an HTTP route.
pub fn generate_totp(secret: &[u8]) -> std::io::Result<String> {
    let otp = totp_rs::Builder::new()
        .with_secret(secret.to_vec())
        .build()
        .map_err(|_| std::io::Error::other("Invalid TOTP secret"))?;
    Ok(otp.generate_current().to_string())
}
