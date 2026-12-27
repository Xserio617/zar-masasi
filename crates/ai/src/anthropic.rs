use std::ops::ControlFlow;

use async_trait::async_trait;
use reqwest::{Client, Url, header::HeaderValue};
use serde_json::{Value, json};

use crate::{
    AiError, AssistantMessage, Item, Model, Reply, Request, Stop, ToolCall, Usage,
    http::{arguments, client, endpoint, json as parse, read_events, secret},
};

const VERSION: &str = "2026-10-21";
const MAX_TOKENS: u32 = 16_000;

pub struct Anthropic {
    client: Client,
    url: Url,
    key: HeaderValue,
    model: String,
}

impl Anthropic {
    pub fn new(base_url: &str, key: &str, model: &str) -> Result<Self, AiError> {
        Ok(Self {
            url: endpoint(base_url, "/v1/messages")?,
            client: client()?,
            key: secret(key)?,
            model: model.to_owned(),
        })
    }

    fn body(&self, req: &Request) -> Value {
        let tools: Vec<Value> = req
            .tools
            .iter()
            .map(|t| json!({"name": t.name, "description": t.description, "input_schema": t.input_schema}))
            .collect();
        let mut body = json!({
            "model": self.model,
            "max_tokens": MAX_TOKENS,
            "stream": true,
            "system": req.system,
            "tools": tools,
            "messages": req.items.iter().map(message).collect::<Vec<_>>(),
        });
        // Requests with tools come in rows that share their beginning: the
        // tools and rules from turn to turn, everything within a turn. Writing
        // to the cache costs extra, so a request nothing follows goes without.
        if !req.tools.is_empty() {
            let keep = json!({"type": "ephemeral"});
            body["system"] = json!([{"type": "text", "text": req.system, "cache_control": keep}]);
            body["cache_control"] = keep;
        }
        body
    }
}

fn message(item: &Item) -> Value {
    match item {
        Item::User(text) => json!({"role": "user", "content": text}),
        Item::AssistantText(text) => json!({"role": "assistant", "content": text}),
        Item::Assistant(m) => json!({"role": "assistant", "content": m.raw}),
        Item::ToolResults(results) => {
            let content: Vec<Value> = results
                .iter()
                .map(|r| {
                    json!({"type": "tool_result", "tool_use_id": r.call_id,
                           "content": r.content, "is_error": r.is_error})
                })
                .collect();
            json!({"role": "user", "content": content})
        }
    }
}

/// A content block being received. Tool arguments arrive as pieces of JSON.
struct Block {
    value: Value,
    arguments: String,
}

#[derive(Default)]
struct Received {
    blocks: Vec<Block>,
    stop: Option<String>,
    /// Sent anew, written to the cache, read from the cache.
    input: [u64; 3],
    output: u64,
}

fn str_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}

fn append(value: &mut Value, key: &str, piece: &str) {
    let joined = format!("{}{piece}", str_of(value, key));
    value[key] = joined.into();
}

impl Received {
    fn event(
        &mut self,
        e: &Value,
        on_text: &(dyn Fn(&str) + Send + Sync),
    ) -> Result<ControlFlow<()>, AiError> {
        match str_of(e, "type") {
            "message_start" => self.count(&e["message"]["usage"]),
            "content_block_start" => {
                self.blocks.push(Block { value: e["content_block"].clone(), arguments: String::new() });
            }
            "content_block_delta" => {
                let index = e["index"].as_u64().ok_or(AiError::BadResponse)? as usize;
                let block = self.blocks.get_mut(index).ok_or(AiError::BadResponse)?;
                let d = &e["delta"];
                match str_of(d, "type") {
                    "text_delta" => {
                        append(&mut block.value, "text", str_of(d, "text"));
                        on_text(str_of(d, "text"));
                    }
                    "input_json_delta" => block.arguments.push_str(str_of(d, "partial_json")),
                    "thinking_delta" => append(&mut block.value, "thinking", str_of(d, "thinking")),
                    "signature_delta" => append(&mut block.value, "signature", str_of(d, "signature")),
                    _ => {}
                }
            }
            "message_delta" => {
                if let Some(reason) = e["delta"]["stop_reason"].as_str() {
                    self.stop = Some(reason.to_owned());
                }
                self.count(&e["usage"]);
            }
            "message_stop" => return Ok(ControlFlow::Break(())),
            "error" => {
                return Err(match str_of(&e["error"], "type") {
                    "overloaded_error" | "api_error" | "timeout_error" => AiError::Overloaded,
                    "rate_limit_error" => AiError::RateLimited,
                    "authentication_error" | "permission_error" => AiError::InvalidKey,
                    _ => AiError::BadRequest,
                });
            }
            _ => {}
        }
        Ok(ControlFlow::Continue(()))
    }

    /// Counts are cumulative, so the last one wins.
    fn count(&mut self, usage: &Value) {
        let kinds = ["input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens"];
        for (count, kind) in self.input.iter_mut().zip(kinds) {
            *count = usage[kind].as_u64().unwrap_or(*count);
        }
        self.output = usage["output_tokens"].as_u64().unwrap_or(self.output);
    }

    fn finish(self) -> Reply {
        let (mut text, mut tool_calls, mut raw) = (String::new(), vec![], vec![]);
        for Block { mut value, arguments: pieces } in self.blocks {
            match str_of(&value, "type") {
                "text" => {
                    let part = str_of(&value, "text");
                    if part.is_empty() {
                        continue; // the API refuses empty text blocks
                    }
                    text.push_str(part);
                }
                "tool_use" => {
                    let input = arguments(&pieces);
                    value["input"] = input.clone().unwrap_or_else(|_| json!({}));
                    tool_calls.push(ToolCall {
                        id: str_of(&value, "id").to_owned(),
                        name: str_of(&value, "name").to_owned(),
                        input,
                    });
                }
                _ => {}
            }
            raw.push(value);
        }
        let stop = match self.stop.as_deref() {
            Some("end_turn" | "stop_sequence") => Stop::End,
            Some("tool_use") => Stop::ToolUse,
            Some("max_tokens" | "model_context_window_exceeded") => Stop::MaxTokens,
            Some("refusal") => Stop::Refusal,
            other => Stop::Other(other.unwrap_or_default().to_owned()),
        };
        Reply {
            message: AssistantMessage { text, tool_calls, raw: Value::Array(raw) },
            stop,
            usage: Some(Usage {
                input_tokens: self.input.iter().sum(),
                output_tokens: self.output,
                cached_tokens: self.input[2],
            }),
        }
    }
}

#[async_trait]
impl Model for Anthropic {
    async fn reply(&self, req: &Request, on_text: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        let response = self
            .client
            .post(self.url.clone())
            .header("x-api-key", self.key.clone())
            .header("anthropic-version", VERSION)
            .json(&self.body(req))
            .send()
            .await
            .map_err(|_| AiError::Network)?;
        let mut received = Received::default();
        read_events(response, |e| received.event(&parse(e)?, on_text)).await?;
        Ok(received.finish())
    }
}
