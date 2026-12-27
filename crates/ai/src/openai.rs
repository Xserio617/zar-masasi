use std::ops::ControlFlow;

use async_trait::async_trait;
use reqwest::{Client, Url, header::HeaderValue};
use serde_json::{Value, json};

use crate::{
    AiError, AssistantMessage, Item, Model, Reply, Request, Stop, ToolCall, Usage,
    http::{arguments, client, endpoint, json as parse, read_events, secret, status_error},
};

/// Any service that speaks the OpenAI chat completions format.
pub struct OpenAiCompat {
    client: Client,
    url: Url,
    auth: Option<HeaderValue>,
    model: String,
    /// Whether the service knows the `thinking` field. Others may refuse it.
    thinking: bool,
}

impl OpenAiCompat {
    pub fn new(base_url: &str, key: Option<&str>, model: &str) -> Result<Self, AiError> {
        Ok(Self {
            url: endpoint(base_url, "/chat/completions")?,
            client: client()?,
            auth: key.map(|k| secret(&format!("Bearer {k}"))).transpose()?,
            model: model.to_owned(),
            thinking: false,
        })
    }

    /// DeepSeek's own service, which can switch reasoning on and off.
    pub fn deepseek(base_url: &str, key: &str, model: &str) -> Result<Self, AiError> {
        Ok(Self { thinking: true, ..Self::new(base_url, Some(key), model)? })
    }

    fn body(&self, req: &Request) -> Value {
        let mut messages = vec![json!({"role": "system", "content": req.system})];
        for item in &req.items {
            match item {
                Item::User(text) => messages.push(json!({"role": "user", "content": text})),
                Item::AssistantText(text) => messages.push(json!({"role": "assistant", "content": text})),
                Item::Assistant(m) => messages.push(m.raw.clone()),
                Item::ToolResults(results) => messages.extend(results.iter().map(|r| {
                    let prefix = if r.is_error { "ERROR: " } else { "" };
                    json!({"role": "tool", "tool_call_id": r.call_id, "content": format!("{prefix}{}", r.content)})
                })),
            }
        }
        let mut body = json!({
            "model": self.model,
            "stream": true,
            "stream_options": {"include_usage": true},
            "messages": messages,
        });
        if self.thinking {
            body["thinking"] = json!({"type": if req.think { "enabled" } else { "disabled" }});
        }
        if !req.tools.is_empty() {
            body["tools"] = req
                .tools
                .iter()
                .map(|t| {
                    json!({"type": "function", "function":
                        {"name": t.name, "description": t.description, "parameters": t.input_schema}})
                })
                .collect();
        }
        body
    }
}

struct Call {
    index: u64,
    id: String,
    name: String,
    arguments: String,
}

#[derive(Default)]
struct Received {
    text: String,
    calls: Vec<Call>,
    /// Reasoning fields some providers need back within the same turn.
    reasoning_details: Vec<Value>,
    reasoning_content: String,
    stop: Option<String>,
    usage: Option<Usage>,
}

impl Received {
    fn event(&mut self, e: &Value, on_text: &(dyn Fn(&str) + Send + Sync)) -> Result<(), AiError> {
        if let Some(error) = e.get("error").filter(|v| !v.is_null()) {
            let code = error["code"].as_u64().and_then(|c| u16::try_from(c).ok()).unwrap_or(500);
            return Err(status_error(code));
        }
        if let Some(u) = e["usage"].as_object() {
            let n = |key: &str| u.get(key).and_then(Value::as_u64).unwrap_or_default();
            // DeepSeek has its own name for it.
            let cached = u.get("prompt_tokens_details").and_then(|d| d["cached_tokens"].as_u64());
            self.usage = Some(Usage {
                input_tokens: n("prompt_tokens"),
                output_tokens: n("completion_tokens"),
                cached_tokens: cached.unwrap_or_else(|| n("prompt_cache_hit_tokens")),
            });
        }
        let choice = &e["choices"][0];
        if let Some(reason) = choice["finish_reason"].as_str() {
            self.stop = Some(reason.to_owned());
        }
        let delta = &choice["delta"];
        if let Some(text) = delta["content"].as_str().filter(|t| !t.is_empty()) {
            self.text.push_str(text);
            on_text(text);
        }
        self.reasoning_details.extend(delta["reasoning_details"].as_array().into_iter().flatten().cloned());
        self.reasoning_content.push_str(delta["reasoning_content"].as_str().unwrap_or_default());
        for piece in delta["tool_calls"].as_array().into_iter().flatten() {
            self.tool_piece(piece);
        }
        Ok(())
    }

    fn tool_piece(&mut self, piece: &Value) {
        let index = piece["index"].as_u64().unwrap_or_default();
        let id = piece["id"].as_str().unwrap_or_default();
        let known = self.calls.iter().rposition(|c| c.index == index && (id.is_empty() || c.id == id));
        let at = known.unwrap_or_else(|| {
            let id = if id.is_empty() { format!("call_{}", self.calls.len()) } else { id.to_owned() };
            self.calls.push(Call { index, id, name: String::new(), arguments: String::new() });
            self.calls.len() - 1
        });
        let call = &mut self.calls[at];
        if let Some(name) = piece["function"]["name"].as_str().filter(|n| !n.is_empty()) {
            call.name = name.to_owned();
        }
        call.arguments.push_str(piece["function"]["arguments"].as_str().unwrap_or_default());
    }

    fn finish(self) -> Reply {
        let mut raw = json!({"role": "assistant", "content": self.text});
        if !self.reasoning_details.is_empty() {
            raw["reasoning_details"] = self.reasoning_details.into();
        }
        if !self.reasoning_content.is_empty() {
            raw["reasoning_content"] = self.reasoning_content.into();
        }
        let tool_calls: Vec<ToolCall> = self
            .calls
            .into_iter()
            .map(|c| ToolCall { id: c.id, name: c.name, input: arguments(&c.arguments) })
            .collect();
        if !tool_calls.is_empty() {
            raw["tool_calls"] = tool_calls
                .iter()
                .map(|c| {
                    let input = c.input.as_ref().map_or_else(|_| "{}".to_owned(), Value::to_string);
                    json!({"id": c.id, "type": "function", "function": {"name": c.name, "arguments": input}})
                })
                .collect();
        }
        let stop = match self.stop.as_deref() {
            Some("length") => Stop::MaxTokens,
            Some("content_filter") => Stop::Refusal,
            // Some servers report "stop" next to tool calls.
            Some("stop" | "tool_calls") if !tool_calls.is_empty() => Stop::ToolUse,
            Some("stop") => Stop::End,
            other => Stop::Other(other.unwrap_or_default().to_owned()),
        };
        Reply { message: AssistantMessage { text: self.text, tool_calls, raw }, stop, usage: self.usage }
    }
}

#[async_trait]
impl Model for OpenAiCompat {
    async fn reply(&self, req: &Request, on_text: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        let mut post = self.client.post(self.url.clone()).json(&self.body(req));
        if let Some(auth) = &self.auth {
            post = post.header("authorization", auth.clone());
        }
        let response = post.send().await.map_err(|_| AiError::Network)?;
        let mut received = Received::default();
        let read = read_events(response, |e| {
            if e == "[DONE]" {
                return Ok(ControlFlow::Break(()));
            }
            received.event(&parse(e)?, on_text)?;
            Ok(ControlFlow::Continue(()))
        })
        .await;
        match read {
            // Not every server sends [DONE] after the finish reason.
            Err(AiError::Network) if received.stop.is_some() => {}
            other => other?,
        }
        Ok(received.finish())
    }
}
