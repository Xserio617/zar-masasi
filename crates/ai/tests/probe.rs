use std::sync::Mutex;

use async_trait::async_trait;
use serde_json::json;
use zar_ai::*;

/// Answers in order and remembers how many tools each request had.
struct Fake(Mutex<Vec<Result<Reply, AiError>>>, Mutex<Vec<usize>>);

#[async_trait]
impl Model for Fake {
    async fn reply(&self, r: &Request, _: &(dyn Fn(&str) + Send + Sync)) -> Result<Reply, AiError> {
        self.1.lock().unwrap().push(r.tools.len());
        self.0.lock().unwrap().remove(0)
    }
}
fn reply(tool: bool) -> Result<Reply, AiError> {
    let call = ToolCall { id: "1".into(), name: "ping".into(), input: Ok(json!({})) };
    let message = AssistantMessage {
        text: "hi".into(),
        tool_calls: if tool { vec![call] } else { vec![] },
        raw: json!([]),
    };
    Ok(Reply { message, stop: if tool { Stop::ToolUse } else { Stop::End }, usage: None })
}
async fn run(answers: Vec<Result<Reply, AiError>>) -> (Result<Probe, AiError>, Vec<usize>) {
    let f = Fake(Mutex::new(answers), Mutex::default());
    let r = probe(&f).await;
    (r, f.1.into_inner().unwrap())
}

#[tokio::test]
async fn ready_when_the_tool_is_called() {
    assert_eq!(run(vec![reply(true)]).await, (Ok(Probe::Ready), vec![1]));
}
#[tokio::test]
async fn text_only_means_no_tools() {
    assert_eq!(run(vec![reply(false)]).await.0, Ok(Probe::NoToolSupport));
}
#[tokio::test]
async fn refused_tools_field_means_no_tools() {
    for e in [AiError::BadRequest, AiError::ModelNotFound] {
        assert_eq!(run(vec![Err(e), reply(false)]).await, (Ok(Probe::NoToolSupport), vec![1, 0]));
        assert_eq!(run(vec![Err(e), Err(e)]).await.0, Err(e));
    }
}
#[tokio::test]
async fn other_errors_pass_through() {
    assert_eq!(run(vec![Err(AiError::InvalidKey)]).await, (Err(AiError::InvalidKey), vec![1]));
}
