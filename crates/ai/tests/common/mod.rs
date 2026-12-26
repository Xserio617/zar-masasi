#![allow(dead_code)]
use std::sync::Mutex;

use serde_json::{Value, json};
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::method};
use zar_ai::*;

pub fn sse(events: &[Value]) -> String {
    events.iter().map(|e| format!("data: {e}\n\n")).collect()
}

pub async fn server(status: u16, body: String) -> MockServer {
    let s = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(status).set_body_raw(body, "text/event-stream"))
        .mount(&s)
        .await;
    s
}

pub fn request(items: Vec<Item>) -> Request {
    Request {
        system: "SYS".into(),
        tools: vec![ToolSpec {
            name: "ability_check".into(),
            description: "Roll".into(),
            input_schema: json!({"type":"object"}),
        }],
        items,
        think: true,
    }
}

pub fn hello() -> Request {
    request(vec![Item::User("Selam".into())])
}

/// Sends a request and collects the streamed pieces.
pub async fn send(m: &dyn Model, r: &Request) -> (Result<Reply, AiError>, Vec<String>) {
    let seen = Mutex::new(vec![]);
    let reply = m.reply(r, &|t: &str| seen.lock().unwrap().push(t.to_owned())).await;
    (reply, seen.into_inner().unwrap())
}

pub async fn sent_body(s: &MockServer, n: usize) -> Value {
    s.received_requests().await.unwrap()[n].body_json().unwrap()
}

pub const STATUSES: [(u16, AiError); 10] = [
    (402, AiError::NoCredit),
    (400, AiError::BadRequest),
    (401, AiError::InvalidKey),
    (403, AiError::InvalidKey),
    (404, AiError::ModelNotFound),
    (429, AiError::RateLimited),
    (500, AiError::Overloaded),
    (503, AiError::Overloaded),
    (529, AiError::Overloaded),
    (302, AiError::BadResponse),
];
