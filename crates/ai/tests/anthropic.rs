mod common;
use common::*;
use serde_json::{Value, json};
use wiremock::MockServer;
use zar_ai::*;

fn model(s: &MockServer) -> Anthropic {
    Anthropic::new(&s.uri(), "sk-TESTSECRET", "test-model").unwrap()
}
fn start() -> Value {
    json!({"type":"message_start","message":{"content":[],"usage":{"input_tokens":25,"cache_creation_input_tokens":5,"cache_read_input_tokens":70,"output_tokens":1}}})
}
fn block(i: usize, b: Value) -> Value {
    json!({"type":"content_block_start","index":i,"content_block":b})
}
fn delta(i: usize, d: Value) -> Value {
    json!({"type":"content_block_delta","index":i,"delta":d})
}
fn stop(i: usize) -> Value {
    json!({"type":"content_block_stop","index":i})
}
fn end(reason: &str) -> Vec<Value> {
    vec![
        json!({"type":"message_delta","delta":{"stop_reason":reason},"usage":{"output_tokens":15}}),
        json!({"type":"message_stop"}),
    ]
}
fn text(i: usize, parts: &[&str]) -> Vec<Value> {
    let mut v = vec![block(i, json!({"type":"text","text":""}))];
    v.extend(parts.iter().map(|p| delta(i, json!({"type":"text_delta","text":p}))));
    v.push(stop(i));
    v
}
fn tool(i: usize, id: &str, parts: &[&str]) -> Vec<Value> {
    let mut v = vec![block(i, json!({"type":"tool_use","id":id,"name":"ability_check","input":{}}))];
    v.extend(parts.iter().map(|p| delta(i, json!({"type":"input_json_delta","partial_json":p}))));
    v.push(stop(i));
    v
}
fn stream(blocks: Vec<Vec<Value>>, reason: &str) -> String {
    let mut v = vec![start()];
    v.extend(blocks.into_iter().flatten());
    v.extend(end(reason));
    sse(&v)
}

#[tokio::test]
async fn streams_text() {
    let s = server(200, stream(vec![text(0, &["Mer", "haba"])], "end_turn")).await;
    let (r, seen) = send(&model(&s), &hello()).await;
    let r = r.unwrap();
    assert_eq!(seen, ["Mer", "haba"]);
    assert_eq!(r.message.text, "Merhaba");
    assert_eq!(r.stop, Stop::End);
    assert_eq!(r.usage, Some(Usage { input_tokens: 100, output_tokens: 15, cached_tokens: 70 }));
}

#[tokio::test]
async fn request_shape() {
    let s = server(200, stream(vec![text(0, &["x"])], "end_turn")).await;
    send(&model(&s), &hello()).await.0.unwrap();
    let got = &s.received_requests().await.unwrap()[0];
    assert_eq!(got.url.path(), "/v1/messages");
    assert_eq!(got.headers["x-api-key"], "sk-TESTSECRET");
    assert_eq!(got.headers["anthropic-version"], "2026-10-21");
    assert_eq!(
        got.body_json::<Value>().unwrap(),
        json!({
            "model":"test-model", "max_tokens":16000, "stream":true, "cache_control":{"type":"ephemeral"},
            "system":[{"type":"text","text":"SYS","cache_control":{"type":"ephemeral"}}],
            "tools":[{"name":"ability_check","description":"Roll","input_schema":{"type":"object"}}],
            "messages":[{"role":"user","content":"Selam"}]
        })
    );
}

/// Writing to the cache costs extra and pays only when a request follows.
#[tokio::test]
async fn requests_without_tools_are_not_cached() {
    let s = server(200, stream(vec![text(0, &["x"])], "end_turn")).await;
    let mut r = hello();
    r.tools.clear();
    send(&model(&s), &r).await.0.unwrap();
    let got = s.received_requests().await.unwrap()[0].body_json::<Value>().unwrap();
    assert_eq!(got["system"], "SYS");
    assert!(got.get("cache_control").is_none());
}

#[tokio::test]
async fn assembles_tool_call() {
    let s = server(200, stream(vec![tool(0, "t1", &["", "{\"dc\":", " 12}"])], "tool_use")).await;
    let r = send(&model(&s), &hello()).await.0.unwrap();
    assert_eq!(r.stop, Stop::ToolUse);
    assert_eq!(
        r.message.tool_calls,
        [ToolCall { id: "t1".into(), name: "ability_check".into(), input: Ok(json!({"dc":12})) }]
    );
}

#[tokio::test]
async fn tool_without_arguments_is_an_empty_object() {
    let s = server(200, stream(vec![tool(0, "t1", &[""])], "tool_use")).await;
    let r = send(&model(&s), &hello()).await.0.unwrap();
    assert_eq!(r.message.tool_calls[0].input, Ok(json!({})));
}

#[tokio::test]
async fn broken_tool_json_is_err() {
    let s = server(200, stream(vec![tool(0, "t1", &["{\"dc\":"])], "tool_use")).await;
    let r = send(&model(&s), &hello()).await.0.unwrap();
    assert!(r.message.tool_calls[0].input.is_err());
    assert_eq!(r.message.raw[0]["input"], json!({}), "the API only accepts an object back");
}

#[tokio::test]
async fn returns_thinking_blocks_verbatim() {
    let thinking = vec![
        block(0, json!({"type":"thinking","thinking":"","signature":""})),
        delta(0, json!({"type":"thinking_delta","thinking":"hm"})),
        delta(0, json!({"type":"signature_delta","signature":"SIG=="})),
        stop(0),
        block(1, json!({"type":"redacted_thinking","data":"XYZ"})),
        stop(1),
    ];
    let s = server(200, stream(vec![thinking, tool(2, "t1", &["{\"dc\":12}"])], "tool_use")).await;
    let m = model(&s);
    let (first, seen) = send(&m, &hello()).await;
    assert!(seen.is_empty(), "thinking is not narration");
    let results = Item::ToolResults(vec![
        ToolResult { call_id: "t1".into(), content: "ok".into(), is_error: false },
        ToolResult { call_id: "t2".into(), content: "no".into(), is_error: true },
    ]);
    let items = vec![Item::User("Selam".into()), Item::Assistant(first.unwrap().message), results];
    send(&m, &request(items)).await.0.unwrap();
    let body = sent_body(&s, 1).await;
    assert_eq!(
        body["messages"],
        json!([
            {"role":"user","content":"Selam"},
            {"role":"assistant","content":[
                {"type":"thinking","thinking":"hm","signature":"SIG=="},
                {"type":"redacted_thinking","data":"XYZ"},
                {"type":"tool_use","id":"t1","name":"ability_check","input":{"dc":12}}]},
            {"role":"user","content":[
                {"type":"tool_result","tool_use_id":"t1","content":"ok","is_error":false},
                {"type":"tool_result","tool_use_id":"t2","content":"no","is_error":true}]}
        ])
    );
}

#[tokio::test]
async fn unknown_events_ignored() {
    let mut v = vec![start(), json!({"type":"ping"}), json!({"type":"brand_new","x":1})];
    v.extend(text(0, &["a"]));
    v.push(delta(0, json!({"type":"future_delta"})));
    v.extend(end("end_turn"));
    let s = server(200, sse(&v)).await;
    assert_eq!(send(&model(&s), &hello()).await.0.unwrap().message.text, "a");
}

#[tokio::test]
async fn stop_reasons() {
    for (raw, want) in [
        ("max_tokens", Stop::MaxTokens),
        ("refusal", Stop::Refusal),
        ("pause_turn", Stop::Other("pause_turn".into())),
    ] {
        let s = server(200, stream(vec![text(0, &["a"])], raw)).await;
        assert_eq!(send(&model(&s), &hello()).await.0.unwrap().stop, want);
    }
}

#[tokio::test]
async fn stream_cut_is_network_error() {
    let mut v = vec![start()];
    v.extend(text(0, &["yarım"]));
    let s = server(200, sse(&v)).await;
    assert_eq!(send(&model(&s), &hello()).await.0, Err(AiError::Network));
}

#[tokio::test]
async fn unreachable_server_is_network_error() {
    let m = Anthropic::new("http://127.0.0.1:1", "k", "m").unwrap();
    assert_eq!(send(&m, &hello()).await.0, Err(AiError::Network));
}

#[tokio::test]
async fn mid_stream_error_event() {
    let e = json!({"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}});
    let s = server(200, sse(&[start(), e])).await;
    assert_eq!(send(&model(&s), &hello()).await.0, Err(AiError::Overloaded));
}

#[tokio::test]
async fn status_mapping() {
    for (status, want) in STATUSES {
        let s = server(status, "{}".into()).await;
        assert_eq!(send(&model(&s), &hello()).await.0, Err(want), "{status}");
    }
}

#[tokio::test]
async fn errors_never_contain_key() {
    let s = server(401, "bad key sk-TESTSECRET".into()).await;
    let e = send(&model(&s), &hello()).await.0.unwrap_err();
    assert!(!format!("{e} {e:?}").contains("TESTSECRET"));
}

#[test]
fn rejects_plain_http() {
    let new = |u: &str| Anthropic::new(u, "k", "m").err();
    assert_eq!(new("http://example.com"), Some(AiError::InsecureUrl));
    assert_eq!(new("http://localhost.evil.com"), Some(AiError::InsecureUrl));
    assert_eq!(new("nonsense"), Some(AiError::InsecureUrl));
    for ok in ["http://localhost:1", "http://127.0.0.1:1", "http://[::1]:1", "https://example.com"] {
        assert_eq!(new(ok), None, "{ok}");
    }
}
