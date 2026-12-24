use super::*;
use webauthn_rs::prelude::Url;

pub(super) struct Gate {
    pub site: String,
    secret: Zeroizing<String>,
    host: String,
}
pub(super) fn configure(
    origin: &str,
    site: Option<String>,
    secret: Option<String>,
) -> io::Result<Option<Gate>> {
    if site.is_none() && secret.is_none() {
        return Ok(None);
    }
    let bad = || io::Error::other("Invalid Turnstile configuration");
    let valid = |s: &String| {
        (10..=256).contains(&s.len())
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
    };
    let site = site.filter(valid).ok_or_else(bad)?;
    let secret = Zeroizing::new(secret.filter(valid).ok_or_else(bad)?);
    if site == *secret {
        return Err(bad());
    }
    let url = Url::parse(origin).map_err(|_| bad())?;
    let host = url.domain().ok_or_else(bad)?.to_owned();
    Ok(Some(Gate { site, secret, host }))
}
impl Gate {
    pub(super) fn accepts(&self, result: &Value) -> bool {
        result["success"] == true && result["action"] == "login" && result["hostname"] == self.host
    }
    pub(super) async fn check(&self, token: String) -> AuthResult<()> {
        if token.is_empty() || token.len() > 2048 {
            return Err(denied());
        }
        let result = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            verify(&self.secret, &token),
        )
        .await
        .ok()
        .flatten()
        .ok_or_else(denied)?;
        self.accepts(&result).then_some(()).ok_or_else(denied)
    }
}

#[cfg(test)]
async fn verify(_: &str, _: &str) -> Option<Value> {
    None
}

#[cfg(not(test))]
async fn verify(secret: &str, token: &str) -> Option<Value> {
    use http_body_util::{BodyExt, Full, Limited};
    use hyper::{Request, body::Bytes, client::conn::http1};
    use hyper_util::rt::TokioIo;
    use tokio_rustls::{
        TlsConnector,
        rustls::{ClientConfig, RootCertStore},
    };
    const HOST: &str = "challenges.cloudflare.com";
    let mut roots = RootCertStore::empty();
    roots
        .roots
        .extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    // Keep the existing ring backend local to this client even when a caller
    // enables another rustls provider in the same process.
    let config = ClientConfig::builder_with_provider(Arc::new(
        tokio_rustls::rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .ok()?
    .with_root_certificates(roots)
    .with_no_client_auth();
    let socket = tokio::net::TcpStream::connect((HOST, 443)).await.ok()?;
    let tls = TlsConnector::from(Arc::new(config))
        .connect(HOST.try_into().ok()?, socket)
        .await
        .ok()?;
    let (mut sender, connection) = http1::handshake(TokioIo::new(tls)).await.ok()?;
    let body = serde_json::to_vec(&json!({"secret":secret,"response":token})).ok()?;
    let req = Request::post("/turnstile/v0/siteverify")
        .header("Host", HOST)
        .header("Content-Type", "application/json")
        .header("Connection", "close")
        .body(Full::new(Bytes::from(body)))
        .ok()?;
    let read = async {
        let res = sender.send_request(req).await.ok()?;
        if !res.status().is_success() {
            return None;
        }
        let bytes = Limited::new(res.into_body(), 16384)
            .collect()
            .await
            .ok()?
            .to_bytes();
        serde_json::from_slice(&bytes).ok()
    };
    tokio::pin!(read);
    tokio::select! {result=&mut read=>result,_=connection=>read.await}
}
