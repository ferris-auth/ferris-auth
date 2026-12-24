use super::*;

impl KeyPolicy {
    /// Better Auth server response. Internal storage failures stay errors.
    pub async fn verify_api_key(
        self,
        compile: impl Compiler,
        db: &impl Source,
        raw: &str,
        config: &str,
        org: &str,
        resource: &str,
        action: &str,
    ) -> Result<Value> {
        let error = match self
            .verify(compile, db, raw, config, org, resource, action)
            .await
        {
            Ok(key) => return Ok(key),
            Err(e) => e,
        };
        let (code, message) = match error.code {
            "KEY_NOT_FOUND" => (error.code, "API Key not found"),
            "KEY_DISABLED" => (error.code, "API Key is disabled"),
            "KEY_EXPIRED" => (error.code, "API Key has expired"),
            "USAGE_EXCEEDED" => (error.code, "API Key has reached its usage limit"),
            "RATE_LIMIT_EXCEEDED" => ("RATE_LIMITED", "Rate limit exceeded."),
            "INVALID_API_KEY" => (error.code, "Invalid API key."),
            _ => return Err(error),
        };
        Ok(json!({"valid":false,"error":{"code":code,"message":message},"key":null}))
    }
}
