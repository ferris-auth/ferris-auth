use super::*;
impl Server {
    pub fn sign(
        &self,
        a: &Account,
        token: &str,
        binding: &str,
        access: bool,
        t: i64,
    ) -> Result<String> {
        let mut c = json!({"sub":a.user,"iss":self.issuer,"aud":self.origin,
            "sid":a.session,"jti":token,"iat":t,"exp":t+300,"binding":binding});
        let typ = if access {
            let cl = self.client()?;
            c["aud"] = json!(cl.resource);
            c["azp"] = json!(cl.id);
            c["client_id"] = json!(cl.id);
            c["scope"] = json!(cl.scope);
            if let Some(name) = &self.org_claim {
                c[name] = json!(a.organization)
            }
            "at+jwt"
        } else {
            "JWT"
        };
        self.key.issue(typ, &c).ok_or(Denied)
    }
    pub fn verified(&self, raw: &str, access: bool) -> Result<Value> {
        let (typ, aud) = if access {
            ("at+jwt", &self.client()?.resource)
        } else {
            ("JWT", &self.origin)
        };
        self.key.verify(raw, typ, &self.issuer, aud).ok_or(Denied)
    }
}
pub fn text<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    v[name].as_str().ok_or(Denied)
}
