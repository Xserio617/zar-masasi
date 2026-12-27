use std::ops::AddAssign;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    /// `Err` when the model sent arguments that are not valid JSON.
    pub input: Result<Value, String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToolResult {
    pub call_id: String,
    pub content: String,
    pub is_error: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AssistantMessage {
    pub text: String,
    pub tool_calls: Vec<ToolCall>,
    /// The provider's own form of this message. It goes back unchanged while
    /// the same turn continues.
    pub raw: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    User(String),
    /// Narration of an earlier turn.
    AssistantText(String),
    /// A message of the current turn.
    Assistant(AssistantMessage),
    ToolResults(Vec<ToolResult>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub system: String,
    pub tools: Vec<ToolSpec>,
    pub items: Vec<Item>,
    /// Whether to reason before answering, where the provider lets us choose.
    pub think: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    End,
    ToolUse,
    MaxTokens,
    Refusal,
    Other(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    /// Everything that was sent, cached or not.
    pub input_tokens: u64,
    pub output_tokens: u64,
    /// The part of the input the provider still had, which costs far less.
    #[serde(default)]
    pub cached_tokens: u64,
}

impl AddAssign for Usage {
    fn add_assign(&mut self, o: Self) {
        self.input_tokens += o.input_tokens;
        self.output_tokens += o.output_tokens;
        self.cached_tokens += o.cached_tokens;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub message: AssistantMessage,
    pub stop: Stop,
    pub usage: Option<Usage>,
}

/// Provider messages are never carried here: some of them echo the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AiError {
    #[error("the provider rejected the key")]
    InvalidKey,
    #[error("the model or address was not found")]
    ModelNotFound,
    #[error("the provider account has no credit")]
    NoCredit,
    #[error("rate limited")]
    RateLimited,
    #[error("the provider is overloaded")]
    Overloaded,
    #[error("the provider rejected the request")]
    BadRequest,
    #[error("the connection failed")]
    Network,
    #[error("the provider sent an unexpected response")]
    BadResponse,
    #[error("the address must use https")]
    InsecureUrl,
}

#[async_trait]
pub trait Model: Send + Sync {
    /// Sends the request. `on_text` receives narration as it arrives.
    async fn reply(&self, req: &Request, on_text: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError>;
}
