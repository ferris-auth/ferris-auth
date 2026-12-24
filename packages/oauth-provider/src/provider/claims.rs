use super::*;
impl Server {
    pub(super) fn sign(&self, a: &Account, token: &str, binding: &str, t: i64) -> Result<String> {
        let mut c = json!({"sub":a.user,"iss":self.issuer,"aud":self.origin,
            "sid":a.session,"jti":token,"iat":t,"exp":t+300,"binding":binding});
        {
            let cl = self.client()?;
            c["aud"] = json!(cl.resource);
            c["azp"] = json!(cl.id);
            c["client_id"] = json!(cl.id);
            c["scope"] = json!(cl.scope);
            if let Some(name) = &self.org_claim {
                c[name] = json!(a.organization)
            }
        }
        self.key.issue("at+jwt", &c).ok_or(Denied)
    }
    pub(super) fn verify_access(&self, raw: &str) -> Result<Value> {
        self.key
            .verify(raw, "at+jwt", &self.issuer, &self.client()?.resource)
            .ok_or(Denied)
    }
}
pub fn text<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    v[name].as_str().ok_or(Denied)
}
