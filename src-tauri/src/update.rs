use std::time::Duration;

use reqwest::{Client, StatusCode};
use semver::Version;
use serde::Deserialize;

use crate::error::AppError;

pub const GITHUB: &str = "https://api.github.com";
/// Fixed here, so that no answer can send the player somewhere else.
pub const DOWNLOAD: &str = "https://github.com/Xserio617/zar-masasi/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// The version of the latest release if it is newer than `current`. Drafts and
/// prereleases are left out by GitHub.
pub async fn newer(api: &str, current: &Version) -> Result<Option<String>, AppError> {
    let network = |_| AppError::new("network");
    let response = Client::builder()
        .user_agent("zar-masasi")
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(network)?
        .get(format!("{api}/repos/Xserio617/zar-masasi/releases/latest"))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(network)?;
    match response.status() {
        StatusCode::OK => {}
        // Nothing has been released yet.
        StatusCode::NOT_FOUND => return Ok(None),
        _ => return Err(AppError::new("network")),
    }
    let release: Release = response.json().await.map_err(|_| AppError::new("bad_response"))?;
    let tag = release.tag_name.trim_start_matches('v');
    let latest = Version::parse(tag).map_err(|_| AppError::new("bad_response"))?;
    Ok((latest > *current).then(|| latest.to_string()))
}
