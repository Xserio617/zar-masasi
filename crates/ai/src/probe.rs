use serde_json::json;

use crate::{AiError, Item, Model, Request, ToolSpec};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    Ready,
    NoToolSupport,
}

/// Checks that the model answers and can call tools. Tool use is asked for in
/// words because some models refuse a forced choice.
pub async fn probe(m: &dyn Model) -> Result<Probe, AiError> {
    let mut request = Request {
        system: "This is a connection test.".to_owned(),
        tools: vec![ToolSpec {
            name: "ping".to_owned(),
            description: "Confirms that tool calls work.".to_owned(),
            input_schema: json!({"type": "object", "properties": {}}),
        }],
        items: vec![Item::User("Call the ping tool now. Do not write anything else.".to_owned())],
        think: false,
    };
    match m.reply(&request, &|_| {}).await {
        Ok(reply) if reply.message.tool_calls.iter().any(|c| c.name == "ping") => Ok(Probe::Ready),
        Ok(_) => Ok(Probe::NoToolSupport),
        // Some servers refuse the whole request when the model has no tools.
        Err(AiError::BadRequest | AiError::ModelNotFound) => {
            request.tools.clear();
            m.reply(&request, &|_| {}).await.map(|_| Probe::NoToolSupport)
        }
        Err(e) => Err(e),
    }
}
