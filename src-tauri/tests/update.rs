use semver::Version;
use serde_json::json;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header_exists, method, path},
};
use zar_app::update::newer;

async fn github(status: u16, body: serde_json::Value) -> MockServer {
    let s = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/repos/Xserio617/zar-masasi/releases/latest"))
        // GitHub refuses requests without one.
        .and(header_exists("user-agent"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&s)
        .await;
    s
}

async fn check(status: u16, body: serde_json::Value) -> Result<Option<String>, &'static str> {
    let s = github(status, body).await;
    newer(&s.uri(), &Version::new(0, 9, 0)).await.map_err(|e| e.code)
}

#[tokio::test]
async fn a_newer_release_is_reported() {
    // As text "0.10.0" would come before "0.9.0".
    assert_eq!(check(200, json!({"tag_name": "v0.10.0"})).await, Ok(Some("0.10.0".into())));
    assert_eq!(check(200, json!({"tag_name": "1.0.0"})).await, Ok(Some("1.0.0".into())));
}

#[tokio::test]
async fn the_same_or_an_older_release_is_not_reported() {
    for tag in ["v0.9.0", "v0.8.7"] {
        assert_eq!(check(200, json!({"tag_name": tag})).await, Ok(None));
    }
}

#[tokio::test]
async fn no_release_yet_is_not_an_error() {
    assert_eq!(check(404, json!({"message": "Not Found"})).await, Ok(None));
}

#[tokio::test]
async fn answers_that_make_no_sense_are_errors() {
    assert_eq!(check(200, json!({"tag_name": "latest"})).await, Err("bad_response"));
    assert_eq!(check(200, json!({})).await, Err("bad_response"));
    assert_eq!(check(403, json!({"message": "rate limit"})).await, Err("network"));
}

#[tokio::test]
async fn no_connection_is_an_error() {
    let result = newer("http://127.0.0.1:1", &Version::new(0, 9, 0)).await;
    assert_eq!(result.map_err(|e| e.code), Err("network"));
}
