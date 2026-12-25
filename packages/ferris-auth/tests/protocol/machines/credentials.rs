use super::*;
use axum::Router;

pub(super) async fn check(app: &Router) {
    for supplied in ["", "&client_secret=", "&client_secret=wrong"] {
        let request = format!("grant_type=client_credentials&client_id=a&resource={A}{supplied}");
        super::super::confidential::rejected_posted_credentials(&exchange(app, request).await);
    }
}
