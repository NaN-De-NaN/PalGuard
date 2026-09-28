//! PalGuard self update check (notification only).
//!
//! The backend performs one bounded HTTPS GET to the fixed GitHub REST
//! endpoint of the public release repository. The renderer supplies no URL,
//! host, or token. Nothing is downloaded, installed, or executed; an update is
//! only reported, and the release page is opened from a backend-built URL.

use reqwest::header::{ACCEPT, USER_AGENT};
use serde::{Deserialize, Serialize};
use std::time::Duration;

const LATEST_RELEASE_ENDPOINT: &str =
    "https://api.github.com/repos/NaN-De-NaN/PalGuard-Releases/releases/latest";
const RELEASES_PAGE_PREFIX: &str = "https://github.com/NaN-De-NaN/PalGuard-Releases/releases/tag/";
const MAX_RESPONSE_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateCheckResult {
    /// `UP_TO_DATE`, `UPDATE_AVAILABLE`, `CHECK_FAILED`, `UNSUPPORTED_VERSION`.
    status: &'static str,
    current_version: String,
    latest_version: Option<String>,
    latest_tag: Option<String>,
    published_at: Option<String>,
    release_page_available: bool,
    reason: Option<String>,
    install_authority: &'static str,
}

#[derive(Debug, Deserialize)]
struct LatestRelease {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    published_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct OpenReleasePageRequest {
    tag: String,
}

/// Strict `MAJOR.MINOR.PATCH` (optional leading `v`). Pre-release/build
/// suffixes are unsupported rather than guessed.
pub(crate) fn parse_version(value: &str) -> Option<(u64, u64, u64)> {
    let text = value.strip_prefix('v').unwrap_or(value);
    let mut parts = text.split('.');
    let mut next = || -> Option<u64> {
        let part = parts.next()?;
        if part.is_empty() || part.len() > 9 || !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        if part.len() > 1 && part.starts_with('0') {
            return None;
        }
        part.parse().ok()
    };
    let version = (next()?, next()?, next()?);
    parts.next().is_none().then_some(version)
}

fn release_page_url(tag: &str) -> Option<String> {
    (tag.starts_with('v') && parse_version(tag).is_some())
        .then(|| format!("{RELEASES_PAGE_PREFIX}{tag}"))
}

fn result(status: &'static str, current: &str) -> UpdateCheckResult {
    UpdateCheckResult {
        status,
        current_version: current.to_owned(),
        latest_version: None,
        latest_tag: None,
        published_at: None,
        release_page_available: false,
        reason: None,
        install_authority: "NONE_NOTIFY_ONLY",
    }
}

/// Pure evaluation of one bounded response body.
pub(crate) fn evaluate(current: &str, body: &[u8]) -> UpdateCheckResult {
    let failed = |reason: &str| {
        let mut value = result("CHECK_FAILED", current);
        value.reason = Some(reason.to_owned());
        value
    };
    let Some(local) = parse_version(current) else {
        let mut value = result("UNSUPPORTED_VERSION", current);
        value.reason = Some("LOCAL_VERSION_UNSUPPORTED".into());
        return value;
    };
    let release: LatestRelease = match serde_json::from_slice(body) {
        Ok(release) => release,
        Err(_) => return failed("RESPONSE_SHAPE_INVALID"),
    };
    if release.draft || release.prerelease {
        return failed("LATEST_RELEASE_NOT_STABLE");
    }
    if release.tag_name.len() > 64 {
        return failed("RESPONSE_SHAPE_INVALID");
    }
    let Some(remote) = parse_version(&release.tag_name) else {
        let mut value = result("UNSUPPORTED_VERSION", current);
        value.reason = Some("RELEASE_TAG_UNSUPPORTED".into());
        return value;
    };
    let published_at = release
        .published_at
        .filter(|text| text.len() <= 40 && text.bytes().all(|b| b.is_ascii_graphic()));
    let mut value = result(
        if remote > local {
            "UPDATE_AVAILABLE"
        } else {
            "UP_TO_DATE"
        },
        current,
    );
    value.latest_version = Some(format!("{}.{}.{}", remote.0, remote.1, remote.2));
    value.release_page_available = release_page_url(&release.tag_name).is_some();
    value.latest_tag = Some(release.tag_name);
    value.published_at = published_at;
    value
}

async fn fetch_latest() -> Result<Vec<u8>, String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .https_only(true)
        .build()
        .map_err(|_| "HTTP_CLIENT_UNAVAILABLE".to_string())?;
    let mut response = client
        .get(LATEST_RELEASE_ENDPOINT)
        .header(ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header(USER_AGENT, concat!("PalGuard/", env!("CARGO_PKG_VERSION")))
        .send()
        .await
        .map_err(|_| "NETWORK_FAILURE".to_string())?;
    if response.url().as_str() != LATEST_RELEASE_ENDPOINT {
        return Err("REDIRECT_REJECTED".into());
    }
    if !response.status().is_success() {
        return Err(format!("HTTP_STATUS_{}", response.status().as_u16()));
    }
    if response
        .content_length()
        .is_some_and(|length| length > MAX_RESPONSE_BYTES as u64)
    {
        return Err("RESPONSE_TOO_LARGE".into());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "NETWORK_FAILURE".to_string())?
    {
        if body.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
            return Err("RESPONSE_TOO_LARGE".into());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Failure here never blocks any other PalGuard feature.
#[tauri::command(rename = "check_palguard_update")]
pub(crate) async fn check_palguard_update_command() -> Result<UpdateCheckResult, String> {
    let current = env!("CARGO_PKG_VERSION");
    Ok(match fetch_latest().await {
        Ok(body) => evaluate(current, &body),
        Err(reason) => {
            let mut value = result("CHECK_FAILED", current);
            value.reason = Some(reason);
            value
        }
    })
}

/// Opens only the fixed public release page for a strictly validated tag.
#[tauri::command(rename = "open_palguard_release_page")]
pub(crate) fn open_palguard_release_page_command(
    request: OpenReleasePageRequest,
) -> Result<String, String> {
    let url = release_page_url(&request.tag).ok_or_else(|| "RELEASE_TAG_INVALID".to_string())?;
    crate::workshop::open_url(&url)?;
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_strict() {
        assert_eq!(parse_version("2.0.0"), Some((2, 0, 0)));
        assert_eq!(parse_version("v10.2.33"), Some((10, 2, 33)));
        for bad in ["", "2.0", "2.0.0.1", "2.0.0-beta", "v2.0.x", "02.0.0", "2..0", " 2.0.0"] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
    }

    #[test]
    fn evaluation_distinguishes_all_states() {
        let body = |tag: &str| format!(r#"{{"tag_name":"{tag}","draft":false,"prerelease":false,"published_at":"2026-09-28T00:00:00Z","html_url":"https://x"}}"#);
        assert_eq!(evaluate("2.0.0", body("v2.1.0").as_bytes()).status, "UPDATE_AVAILABLE");
        assert_eq!(evaluate("2.0.0", body("v2.0.0").as_bytes()).status, "UP_TO_DATE");
        assert_eq!(evaluate("2.1.0", body("v2.0.9").as_bytes()).status, "UP_TO_DATE");
        assert_eq!(
            evaluate("2.0.0", body("v2.1.0-rc1").as_bytes()).status,
            "UNSUPPORTED_VERSION"
        );
        assert_eq!(evaluate("dev", body("v2.1.0").as_bytes()).status, "UNSUPPORTED_VERSION");
        assert_eq!(evaluate("2.0.0", b"not json").status, "CHECK_FAILED");
        assert_eq!(evaluate("2.0.0", b"{}").status, "CHECK_FAILED");
        let prerelease = r#"{"tag_name":"v3.0.0","prerelease":true}"#;
        assert_eq!(evaluate("2.0.0", prerelease.as_bytes()).status, "CHECK_FAILED");
        let update = evaluate("2.0.0", body("v2.1.0").as_bytes());
        assert!(update.release_page_available);
        assert_eq!(update.install_authority, "NONE_NOTIFY_ONLY");
    }

    #[test]
    fn release_page_url_is_fixed_and_tag_validated() {
        assert_eq!(
            release_page_url("v2.1.0").as_deref(),
            Some("https://github.com/NaN-De-NaN/PalGuard-Releases/releases/tag/v2.1.0")
        );
        for bad in ["2.1.0", "v2.1.0/../../x", "v2.1.0?x", "https://evil", "v2.1"] {
            assert_eq!(release_page_url(bad), None, "{bad}");
        }
    }
}
