use std::{net::IpAddr, ops::ControlFlow, time::Duration};

use futures_util::StreamExt;
use reqwest::{Client, Response, StatusCode, Url, header::HeaderValue, redirect::Policy};
use serde_json::Value;

use crate::{AiError, sse::SseParser};

/// Checks the address: https anywhere, http only on this computer.
pub(crate) fn endpoint(base: &str, path: &str) -> Result<Url, AiError> {
    let base = base.trim().trim_end_matches('/');
    let url = Url::parse(&format!("{base}{path}")).map_err(|_| AiError::InsecureUrl)?;
    let host = url.host_str().unwrap_or_default().trim_matches(['[', ']']);
    let local = host == "localhost" || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback());
    match url.scheme() {
        "https" => Ok(url),
        "http" if local => Ok(url),
        _ => Err(AiError::InsecureUrl),
    }
}

/// No redirects: they could carry the key to another address.
pub(crate) fn client() -> Result<Client, AiError> {
    Client::builder()
        .redirect(Policy::none())
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(120))
        .build()
        .map_err(|_| AiError::Network)
}

pub(crate) fn secret(value: &str) -> Result<HeaderValue, AiError> {
    let mut header = HeaderValue::from_str(value).map_err(|_| AiError::InvalidKey)?;
    header.set_sensitive(true);
    Ok(header)
}

fn check_status(status: StatusCode) -> Result<(), AiError> {
    match status.as_u16() {
        200 => Ok(()),
        401 | 403 => Err(AiError::InvalidKey),
        404 => Err(AiError::ModelNotFound),
        429 => Err(AiError::RateLimited),
        400..=499 => Err(AiError::BadRequest),
        500..=599 => Err(AiError::Overloaded),
        _ => Err(AiError::BadResponse),
    }
}

/// Feeds every event to `handle` until it breaks. A stream that ends earlier
/// was cut.
pub(crate) async fn read_events(
    response: Response,
    mut handle: impl FnMut(&str) -> Result<ControlFlow<()>, AiError>,
) -> Result<(), AiError> {
    check_status(response.status())?;
    let mut parser = SseParser::default();
    let mut chunks = response.bytes_stream();
    while let Some(chunk) = chunks.next().await {
        for event in parser.push(&chunk.map_err(|_| AiError::Network)?) {
            if handle(&event)?.is_break() {
                return Ok(());
            }
        }
    }
    Err(AiError::Network)
}

pub(crate) fn json(event: &str) -> Result<Value, AiError> {
    serde_json::from_str(event).map_err(|_| AiError::BadResponse)
}

/// Tool arguments as an object. Models leave them empty when there are none.
pub(crate) fn arguments(text: &str) -> Result<Value, String> {
    if text.trim().is_empty() {
        return Ok(Value::Object(Default::default()));
    }
    match serde_json::from_str(text) {
        Ok(value @ Value::Object(_)) => Ok(value),
        Ok(_) => Err("arguments must be a JSON object".to_owned()),
        Err(e) => Err(format!("arguments are not valid JSON: {e}")),
    }
}
