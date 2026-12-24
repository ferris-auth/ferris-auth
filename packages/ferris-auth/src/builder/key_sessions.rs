use super::Builder;
use crate::ApiKeyRequestSessions;

impl Builder {
    /// Allow user API keys on the explicitly supported standalone routes.
    /// Managed hosts must keep this option disabled.
    pub fn api_key_request_sessions(mut self, options: ApiKeyRequestSessions) -> Self {
        *self.key_sessions_slot() = Some(options);
        self
    }

    pub(crate) fn key_sessions(&self) -> Option<ApiKeyRequestSessions> {
        #[cfg(feature = "sea-orm")]
        return self.3;
        #[cfg(not(feature = "sea-orm"))]
        return self.2;
    }

    fn key_sessions_slot(&mut self) -> &mut Option<ApiKeyRequestSessions> {
        #[cfg(feature = "sea-orm")]
        return &mut self.3;
        #[cfg(not(feature = "sea-orm"))]
        return &mut self.2;
    }
}
