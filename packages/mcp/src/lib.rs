//! Stateless Streamable HTTP, JSON response mode. The caller authenticates
//! every request and provides only the authorized tool to this dispatcher.
use serde::Deserialize;
use serde_json::{Value, json};
pub const VERSION: &str = "2025-11-25";

pub fn mcp() -> auth_core::Plugin {
    let mut p = auth_oauth_provider::oauth_provider();
    if let auth_core::Plugin::OAuthProvider { mcp } = &mut p {
        *mcp = true;
    }
    p
}

#[derive(Deserialize)]
pub struct Request {
    pub jsonrpc: String,
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

pub enum Action {
    Accepted,
    Reply(Value),
    Call(Value),
}
pub fn dispatch(req: Request, name: &str, description: &str) -> Action {
    use Action::*;
    let id = req.id.unwrap_or(Value::Null);
    let error = |n: i64| {
        Reply(json!({"jsonrpc":"2.0","id":id,
        "error":{"code":n,"message":"Unsupported request"}}))
    };
    if req.jsonrpc != "2.0" {
        return error(-32600);
    }
    if req.method == "notifications/initialized" && id.is_null() {
        return Accepted;
    }
    if !(id.is_string() || id.is_i64() || id.is_u64()) {
        return error(-32600);
    }
    let result = match req.method.as_str() {
        "initialize" if req.params["protocolVersion"] == VERSION => json!({
           "protocolVersion":VERSION,"serverInfo":{"name":"mcp","version":env!("CARGO_PKG_VERSION")},
           "capabilities":{"tools":{"listChanged":false}}}),
        "ping" => json!({}),
        "tools/list" => json!({"tools":[{"name":name,"description":description,
             "inputSchema":{"type":"object","properties":{},"additionalProperties":false}}]}),
        "tools/call"
            if req.params["name"] == name
                && req.params.get("arguments").is_none_or(|v| v == &json!({})) =>
        {
            return Call(id);
        }
        "tools/call" | "initialize" => return error(-32602),
        _ => return error(-32601),
    };
    Reply(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
pub fn result(id: Value, data: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"result":{"content":[
       {"type":"text","text":data.to_string()}],"structuredContent":data}})
}
