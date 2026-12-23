use super::Error;
pub const SEND: &str = "/phone-number/send-otp";
pub const VERIFY: &str = "/phone-number/verify";
#[derive(serde::Serialize)]
pub struct Sent {
    message: &'static str,
}
pub const SENT: Sent = Sent {
    message: "code sent",
};
#[derive(serde::Serialize)]
pub struct Problem {
    code: &'static str,
    message: &'static str,
}
impl Error {
    pub fn wire(&self) -> (u16, Option<Problem>) {
        let (code, message) = match self {
            Self::InvalidNumber => ("INVALID_PHONE_NUMBER", "Invalid phone number"),
            Self::Missing => ("OTP_NOT_FOUND", "OTP not found"),
            Self::Invalid => ("INVALID_OTP", "Invalid OTP"),
            Self::Expired => ("OTP_EXPIRED", "OTP expired"),
            Self::Limited => return (429, None),
            Self::Forbidden => return (403, None),
            Self::Unavailable => return (503, None),
            Self::BadBody => return (400, None),
        };
        (400, Some(Problem { code, message }))
    }
}
