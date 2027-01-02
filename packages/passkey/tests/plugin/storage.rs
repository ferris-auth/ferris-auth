use super::*;
use auth_core::storage::passkeys::Op;
use ferris_auth_passkey::host::{Row, Storage};
use host::{Fixture, USER};

#[derive(Default)]
pub struct Data {
    pending: Option<(String, i64)>,
    key: Option<(String, String)>,
    pub advanced: bool,
    pub outcomes: Vec<bool>,
    name: Option<String>,
    credential: Option<String>,
}
struct Fields(Vec<Value>);
impl Row for Fields {
    fn text(&self, i: i32) -> AuthResult<Option<String>> {
        Ok(self.0[i as usize].as_str().map(str::to_owned))
    }
    fn number(&self, i: i32) -> AuthResult<Option<i64>> {
        Ok(self.0[i as usize].as_i64())
    }
}

impl Storage for Fixture {
    type Db = ();
    type Tx = Box<()>;
    fn connect(&self) -> AuthResult<()> {
        Ok(())
    }
    async fn begin(&self, _: &(), _: bool) -> AuthResult<Box<()>> {
        Ok(Box::new(()))
    }
    async fn end(&self, _: Box<()>, commit: bool) -> AuthResult<()> {
        self.data.lock().unwrap().outcomes.push(commit);
        Ok(())
    }
    async fn read<T: Send>(
        &self,
        _: &(),
        op: Op<'_>,
        decode: fn(&dyn Row) -> AuthResult<T>,
    ) -> AuthResult<Vec<T>> {
        let mut data = self.data.lock().unwrap();
        let fields = match op {
            Op::Take(hash, now) => {
                let Some((payload, expiry)) = &data.pending else {
                    return Ok(vec![]);
                };
                let state: Value = serde_json::from_str(payload).unwrap();
                if *expiry <= now || state["handle"] != hash {
                    return Ok(vec![]);
                }
                vec![json!(data.pending.take().unwrap().0)]
            }
            Op::Load(USER) => {
                let Some((_, key)) = &data.key else {
                    return Ok(vec![]);
                };
                vec![json!(key)]
            }
            Op::User("fixture", _) => vec![json!(USER)],
            Op::Metadata(USER) => {
                let Some((id, _)) = &data.key else {
                    return Ok(vec![]);
                };
                let missing = Value::Null;
                vec![
                    json!(id),
                    json!(data.name),
                    json!(data.credential.as_deref().unwrap_or("sample")),
                    json!(0),
                    json!("singleDevice"),
                    json!(0),
                    missing.clone(),
                    missing.clone(),
                    missing,
                ]
            }
            _ => panic!("unexpected read"),
        };
        Ok(vec![decode(&Fields(fields))?])
    }
    async fn write(&self, _: &(), op: Op<'_>) -> AuthResult<u64> {
        let mut data = self.data.lock().unwrap();
        match op {
            Op::Prune(_) => return Ok(0),
            Op::Start(_, payload, expiry, now) => {
                assert_eq!(expiry - now, 120000);
                data.pending = Some((payload.to_owned(), expiry));
            }
            Op::Enroll(r, d) => {
                data.name = d.name.map(str::to_owned);
                data.credential = Some(r.credential.to_owned());
                data.key = Some((r.id.to_owned(), r.key.to_owned()));
            }
            Op::Add(r) => {
                assert_eq!((r.user, r.session), (USER, "first"));
                data.credential = Some(r.credential.to_owned());
                data.key = Some((r.id.to_owned(), r.key.to_owned()))
            }
            Op::Advance { user: USER, .. } => data.advanced = true,
            Op::Revoke(USER, id) => {
                if data.key.as_ref().is_none_or(|k| k.0 != id) {
                    return Ok(0);
                }
                data.key = None;
            }
            _ => panic!("unexpected write"),
        }
        Ok(1)
    }
}
