use super::*;
use std::{future::Future, pin::Pin};
pub type ToolResult<'a> = Pin<Box<dyn Future<Output = Option<Value>> + Send + 'a>>;
#[derive(Clone)]
pub struct Tool {
    pub name: &'static str,
    pub description: &'static str,
    pub run: for<'a> fn(&'a Connection, &'a Account) -> ToolResult<'a>,
}
impl Service {
    pub fn with_tool(mut self, tool: Tool) -> io::Result<Self> {
        if self.handler.is_some()
            || self.tool.is_some()
            || tool.name.is_empty()
            || tool.name.len() > 128
            || !tool
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(fail());
        }
        self.tool = Some(tool);
        Ok(self)
    }
}
