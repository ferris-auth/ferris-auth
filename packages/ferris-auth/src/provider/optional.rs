use super::*;
pub(super) fn optional(s: &Service, mut r: Router<Arc<Server>>) -> Router<Arc<Server>> {
    if s.query_key.is_some() {
        r = self_service::continuation(r);
    }
    if s.clients.is_some() {
        r = clients::routes(r);
    }
    if s.self_service {
        r = self_service::routes(r);
    }
    if s.private.is_some() {
        r = confidential::routes(r);
    }
    if s.oidc {
        r = oidc::routes(r);
    }
    r
}
