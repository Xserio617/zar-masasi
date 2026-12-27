mod common;
use common::*;
use serde_json::{Value, json};
use wiremock::MockServer;
use zar_ai::*;

fn model(s: &MockServer) -> OpenAiCompat {
    OpenAiCompat::new(&format!("{}/v1", s.uri()), Some("sk-TESTSECRET"), "test-model").unwrap()
}
fn chunk(delta: Value) -> Value {
    json!({"choices":[{"index":0,"delta":delta,"finish_reason":null}]})
}
fn finish(reason: &str) -> Value {
    json!({"choices":[{"index":0,"delta":{},"finish_reason":reason}]})
}
fn done(events: &[Value]) -> String {
    sse(events) + "data: [DONE]\n\n"
}
fn call(index: u32, id: Option<&str>, args: &str) -> Value {
    let mut c = json!({"index":index,"function":{"arguments":args}});
    if let Some(id) = id {
        c["id"] = id.into();
        c["type"] = "function".into();
        c["function"]["name"] = "ability_check".into();
    }
    chunk(json!({"tool_calls":[c]}))
}

#[tokio::test]
async fn streams_text_and_usage() {
    let usage = json!({"choices":[],"usage":{"prompt_tokens":25,"completion_tokens":15}});
    let body =
        done(&[chunk(json!({"content":"Mer"})), chunk(json!({"content":"haba"})), finish("stop"), usage]);
    let s = server(200, body).await;
    let (r, seen) = send(&model(&s), &hello()).await;
    let r = r.unwrap();
    assert_eq!(seen, ["Mer", "haba"]);
    assert_eq!((r.message.text.as_str(), r.stop), ("Merhaba", Stop::End));
    assert_eq!(r.usage, Some(Usage { input_tokens: 25, output_tokens: 15, cached_tokens: 0 }));
}

#[tokio::test]
async fn counts_what_the_provider_had_cached() {
    for cached in
        [json!({"prompt_tokens_details":{"cached_tokens":20}}), json!({"prompt_cache_hit_tokens":20})]
    {
        let mut usage = json!({"prompt_tokens":25,"completion_tokens":15});
        usage.as_object_mut().unwrap().extend(cached.as_object().unwrap().clone());
        let s = server(200, done(&[finish("stop"), json!({"choices":[],"usage":usage})])).await;
        let r = send(&model(&s), &hello()).await.0.unwrap();
        assert_eq!(r.usage, Some(Usage { input_tokens: 25, output_tokens: 15, cached_tokens: 20 }));
    }
}

#[tokio::test]
async fn request_shape() {
    let s = server(200, done(&[finish("stop")])).await;
    for base in ["/v1", "/v1/"] {
        let m =
            OpenAiCompat::new(&format!("{}{base}", s.uri()), Some("sk-TESTSECRET"), "test-model").unwrap();
        let r = send(&m, &hello()).await.0.unwrap();
        assert_eq!(r.usage, None);
    }
    for got in s.received_requests().await.unwrap() {
        assert_eq!(got.url.path(), "/v1/chat/completions");
        assert_eq!(got.headers["authorization"], "Bearer sk-TESTSECRET");
        assert_eq!(
            got.body_json::<Value>().unwrap(),
            json!({
                "model":"test-model", "stream":true, "stream_options":{"include_usage":true},
                "tools":[{"type":"function","function":
                    {"name":"ability_check","description":"Roll","parameters":{"type":"object"}}}],
                "messages":[{"role":"system","content":"SYS"},{"role":"user","content":"Selam"}]
            })
        );
    }
}

#[tokio::test]
async fn no_tools_no_tools_field() {
    let s = server(200, done(&[finish("stop")])).await;
    let mut r = hello();
    r.tools.clear();
    send(&model(&s), &r).await.0.unwrap();
    assert!(sent_body(&s, 0).await.get("tools").is_none());
}

#[tokio::test]
async fn no_key_no_auth_header() {
    let s = server(200, done(&[finish("stop")])).await;
    let m = OpenAiCompat::new(&s.uri(), None, "m").unwrap();
    send(&m, &hello()).await.0.unwrap();
    assert!(!s.received_requests().await.unwrap()[0].headers.contains_key("authorization"));
}

#[tokio::test]
async fn assembles_indexed_tool_calls() {
    let body = done(&[
        call(0, Some("a"), ""),
        call(1, Some("b"), "{\"dc\""),
        call(0, None, "{\"dc\":5}"),
        call(1, None, ":6}"),
        finish("tool_calls"),
    ]);
    let s = server(200, body).await;
    let r = send(&model(&s), &hello()).await.0.unwrap();
    assert_eq!(r.stop, Stop::ToolUse);
    let got: Vec<_> = r.message.tool_calls.into_iter().map(|c| (c.id, c.name, c.input)).collect();
    let name = || "ability_check".to_owned();
    assert_eq!(got, [("a".into(), name(), Ok(json!({"dc":5}))), ("b".into(), name(), Ok(json!({"dc":6})))]);
}

#[tokio::test]
async fn separate_calls_sharing_an_index_stay_separate() {
    let body = done(&[call(0, Some("a"), "{\"dc\":5}"), call(0, Some("b"), "{\"dc\":6}"), finish("stop")]);
    let s = server(200, body).await;
    let r = send(&model(&s), &hello()).await.0.unwrap();
    assert_eq!(r.message.tool_calls.len(), 2);
}

#[tokio::test]
async fn stop_with_tool_calls_is_tool_use() {
    let s = server(200, done(&[call(0, Some("a"), "{}"), finish("stop")])).await;
    assert_eq!(send(&model(&s), &hello()).await.0.unwrap().stop, Stop::ToolUse);
}

#[tokio::test]
async fn stop_reasons() {
    for (raw, want) in [("length", Stop::MaxTokens), ("content_filter", Stop::Refusal)] {
        let s = server(200, done(&[call(0, Some("a"), "{}"), finish(raw)])).await;
        assert_eq!(send(&model(&s), &hello()).await.0.unwrap().stop, want);
    }
}

#[tokio::test]
async fn tool_results_are_tool_messages() {
    let details = json!([{"type":"reasoning.encrypted","data":"X"}]);
    let first = chunk(json!({"content":"Bak","reasoning_details":details}));
    let s = server(200, done(&[first, call(0, Some("a"), "{\"dc\":5}"), finish("tool_calls")])).await;
    let m = model(&s);
    let msg = send(&m, &hello()).await.0.unwrap().message;
    let results = Item::ToolResults(vec![
        ToolResult { call_id: "a".into(), content: "ok".into(), is_error: false },
        ToolResult { call_id: "b".into(), content: "no".into(), is_error: true },
    ]);
    let items = vec![
        Item::User("1".into()),
        Item::AssistantText("2".into()),
        Item::User("3".into()),
        Item::Assistant(msg),
        results,
    ];
    send(&m, &request(items)).await.0.unwrap();
    assert_eq!(
        sent_body(&s, 1).await["messages"],
        json!([
            {"role":"system","content":"SYS"},
            {"role":"user","content":"1"}, {"role":"assistant","content":"2"}, {"role":"user","content":"3"},
            {"role":"assistant","content":"Bak","reasoning_details":details,"tool_calls":[
                {"id":"a","type":"function","function":{"name":"ability_check","arguments":"{\"dc\":5}"}}]},
            {"role":"tool","tool_call_id":"a","content":"ok"},
            {"role":"tool","tool_call_id":"b","content":"ERROR: no"}
        ])
    );
}

#[tokio::test]
async fn mid_stream_error() {
    for (code, want) in [(429, AiError::RateLimited), (502, AiError::Overloaded)] {
        let e = json!({"error":{"code":code,"message":"x"},"choices":[{"delta":{"content":""},"finish_reason":"error"}]});
        let s = server(200, sse(&[chunk(json!({"content":"a"})), e])).await;
        assert_eq!(send(&model(&s), &hello()).await.0, Err(want));
    }
}

#[tokio::test]
async fn stream_cut_is_network_error() {
    let s = server(200, sse(&[chunk(json!({"content":"yarım"}))])).await;
    assert_eq!(send(&model(&s), &hello()).await.0, Err(AiError::Network));
}

#[tokio::test]
async fn finish_without_done_is_complete() {
    let s = server(200, sse(&[chunk(json!({"content":"tam"})), finish("stop")])).await;
    assert_eq!(send(&model(&s), &hello()).await.0.unwrap().message.text, "tam");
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
    let s = server(401, "Incorrect API key provided: sk-TESTSECRET".into()).await;
    let e = send(&model(&s), &hello()).await.0.unwrap_err();
    assert!(!format!("{e} {e:?}").contains("TESTSECRET"));
}

#[test]
fn rejects_plain_http() {
    let new = |u: &str| OpenAiCompat::new(u, None, "m").err();
    assert_eq!(new("http://example.com/v1"), Some(AiError::InsecureUrl));
    assert_eq!(new("http://localhost:11434/v1"), None);
}

async fn body_with(m: &OpenAiCompat, s: &MockServer, think: bool) -> Value {
    let mut r = hello();
    r.think = think;
    send(m, &r).await.0.unwrap();
    s.received_requests().await.unwrap().last().unwrap().body_json().unwrap()
}

#[tokio::test]
async fn deepseek_switches_thinking() {
    let s = server(200, done(&[chunk(json!({"content":"a"})), finish("stop")])).await;
    let m = OpenAiCompat::deepseek(&s.uri(), "sk-TESTSECRET", "deepseek-flash").unwrap();
    assert_eq!(body_with(&m, &s, true).await["thinking"]["type"], "enabled");
    assert_eq!(body_with(&m, &s, false).await["thinking"]["type"], "disabled");
}

#[tokio::test]
async fn others_never_get_the_thinking_field() {
    let s = server(200, done(&[chunk(json!({"content":"a"})), finish("stop")])).await;
    assert!(body_with(&model(&s), &s, true).await.get("thinking").is_none());
}
