//! Support Diagnostic Pack: one ZIP with the existing redacted diagnostic
//! report (Markdown + JSON) plus a backend manifest, written only below the
//! PalGuard app-data `reports` directory.
//!
//! The renderer supplies content produced by the existing report exporter
//! (which redacts absolute paths). The backend re-checks every text for
//! absolute paths and credential-looking values and refuses the pack instead
//! of silently shipping them. No raw save data, file content, or reusable
//! authority token is ever read or added here.

use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::{AppHandle, Manager, Runtime};

const MAX_PART_BYTES: usize = 2 * 1024 * 1024;
static PACK_COUNTER: AtomicU64 = AtomicU64::new(0);

const SAFETY_NOTICE: &str = "PalGuard support pack. Contains observed diagnostic evidence summaries only: no save data, no MOD/game file content, no absolute paths, no credentials, and no reusable authority. It does not establish ownership, compatibility, or safe-to-delete authority.";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct SupportPackRequest {
    summary_markdown: String,
    diagnostics_json: String,
    #[serde(default)]
    comparison_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SupportPackResponse {
    filename: String,
    files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Manifest<'a> {
    pack_version: &'static str,
    palguard_version: &'static str,
    generated_at_unix: u64,
    files: &'a [String],
    safety_notice: &'static str,
}

fn is_drive_path_at(bytes: &[u8], index: usize) -> bool {
    bytes[index].is_ascii_alphabetic()
        && (index == 0 || !bytes[index - 1].is_ascii_alphanumeric())
        && bytes.get(index + 1) == Some(&b':')
        && matches!(bytes.get(index + 2), Some(b'\\') | Some(b'/'))
}

fn is_path_boundary(byte: u8) -> bool {
    byte.is_ascii_whitespace()
        || matches!(
            byte,
            b'"' | b'\'' | b'(' | b'[' | b'{' | b'<' | b'>' | b'=' | b',' | b';' | b':' | b'`' | b'|'
        )
}

/// A POSIX absolute path (`/x...`) or home path (`~/`) that starts at a text
/// boundary. `scheme://` URLs are not paths (the `/` after `:` is followed by
/// another `/`), but `//host/share` and `file:` locators are rejected.
fn is_posix_path_at(bytes: &[u8], index: usize) -> bool {
    let at_boundary = index == 0 || is_path_boundary(bytes[index - 1]);
    if !at_boundary {
        return false;
    }
    match bytes[index] {
        b'/' => match bytes.get(index + 1) {
            Some(b'/') => index == 0 || bytes[index - 1] != b':',
            Some(next) => {
                next.is_ascii_alphanumeric() || matches!(next, b'.' | b'_' | b'~' | b'-' | b'$')
            }
            None => false,
        },
        b'~' => bytes.get(index + 1) == Some(&b'/'),
        _ => false,
    }
}

/// Absolute Windows, UNC, POSIX or home paths anywhere in one text value.
pub(crate) fn absolute_path_pattern(text: &str) -> Option<&'static str> {
    let bytes = text.as_bytes();
    if (0..bytes.len()).any(|index| is_drive_path_at(bytes, index)) {
        return Some("ABSOLUTE_PATH");
    }
    if text.contains("\\\\") {
        return Some("UNC_PATH");
    }
    if (0..bytes.len()).any(|index| is_posix_path_at(bytes, index))
        || text.to_ascii_lowercase().contains("file:")
    {
        return Some("ABSOLUTE_PATH");
    }
    None
}

/// Markers of a credential or reusable authority wherever they appear.
const AUTHORITY_MARKERS: &[&str] = &[
    "approvaldigest",
    "approval_digest",
    "approval digest",
    "bearer ",
    "-----begin",
    "ghp_",
    "gho_",
    "ghs_",
    "ghu_",
    "ghr_",
    "github_pat_",
];

/// Words that never belong in a support pack; their presence anywhere
/// refuses the pack instead of attempting partial redaction.
const SENSITIVE_WORDS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "credential",
    "api_key",
    "api-key",
    "apikey",
    "private_key",
    "private key",
];

/// Labels that are sensitive when they label a value (`token: x`,
/// `API key = x`). Whitespace inside a label is normalized, so `api key`,
/// `api  key` and `API Key` are the same label.
const SENSITIVE_LABELS: &[&str] = &[
    "token",
    "authorization",
    "cookie",
    "session",
    "api key",
    "api_key",
    "api-key",
    "apikey",
    "password",
    "passwd",
    "secret",
    "credential",
    "private key",
];

fn labels_a_value(lower: &str, label: &str) -> bool {
    lower.match_indices(label).any(|(index, _)| {
        let rest = &lower[index + label.len()..];
        // Allow a plural label (`tokens:`).
        let rest = rest.strip_prefix('s').unwrap_or(rest);
        rest.trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '_' | '-'))
            .starts_with([':', '='])
    })
}

fn normalized_lower(text: &str) -> String {
    text.to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Credential-shaped or reusable-authority-shaped text: an authority marker
/// anywhere, or a sensitive label that labels a value. Ordinary words (for
/// example a MOD named "SecretBase") are not rejected by this check.
pub(crate) fn credential_shape_pattern(text: &str) -> Option<&'static str> {
    let lower = normalized_lower(text);
    if AUTHORITY_MARKERS.iter().any(|marker| lower.contains(marker)) {
        return Some("AUTHORITY_TOKEN");
    }
    if SENSITIVE_LABELS.iter().any(|label| labels_a_value(&lower, label)) {
        return Some("CREDENTIAL_LIKE");
    }
    None
}

/// Support-pack credential check: the shape check plus sensitive words.
pub(crate) fn credential_pattern(text: &str) -> Option<&'static str> {
    let lower = normalized_lower(text);
    if SENSITIVE_WORDS.iter().any(|word| lower.contains(word)) {
        return Some("CREDENTIAL_LIKE");
    }
    credential_shape_pattern(text)
}

/// Returns the first sensitive-looking pattern found in one text value.
pub(crate) fn sensitive_pattern(text: &str) -> Option<&'static str> {
    absolute_path_pattern(text).or_else(|| credential_pattern(text))
}

fn sensitive_key(key: &str) -> Option<&'static str> {
    let normalized = key
        .chars()
        .filter(|c| !matches!(c, '_' | '-' | ' ' | '.'))
        .collect::<String>()
        .to_ascii_lowercase();
    let sensitive = [
        "token",
        "secret",
        "password",
        "passwd",
        "credential",
        "authorization",
        "apikey",
        "approvaldigest",
        "privatekey",
        "cookie",
        "session",
    ]
    .iter()
    .any(|word| normalized.contains(word));
    if sensitive {
        Some("SENSITIVE_KEY")
    } else {
        sensitive_pattern(key)
    }
}

/// Recursively checks every object key and every string value.
fn check_json(value: &serde_json::Value) -> Option<&'static str> {
    match value {
        serde_json::Value::String(text) => sensitive_pattern(text),
        serde_json::Value::Array(values) => values.iter().find_map(check_json),
        serde_json::Value::Object(map) => map
            .iter()
            .find_map(|(key, value)| sensitive_key(key).or_else(|| check_json(value))),
        _ => None,
    }
}

fn check_json_text(text: &str) -> Result<(), String> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|_| "SUPPORT_PACK_JSON_INVALID".to_string())?;
    match check_json(&value) {
        Some(code) => Err(format!("SUPPORT_PACK_REDACTION_REQUIRED:{code}")),
        None => Ok(()),
    }
}

pub(crate) fn validate(request: &SupportPackRequest) -> Result<(), String> {
    let parts = [
        Some(&request.summary_markdown),
        Some(&request.diagnostics_json),
        request.comparison_json.as_ref(),
    ];
    for part in parts.into_iter().flatten() {
        if part.trim().is_empty() || part.len() > MAX_PART_BYTES || part.contains('\0') {
            return Err("SUPPORT_PACK_CONTENT_INVALID".into());
        }
    }
    if let Some(code) = sensitive_pattern(&request.summary_markdown) {
        return Err(format!("SUPPORT_PACK_REDACTION_REQUIRED:{code}"));
    }
    check_json_text(&request.diagnostics_json)?;
    if let Some(comparison) = &request.comparison_json {
        check_json_text(comparison)?;
    }
    Ok(())
}

pub(crate) fn build_zip(request: &SupportPackRequest, generated_at_unix: u64) -> Result<(Vec<u8>, Vec<String>), String> {
    validate(request)?;
    let mut entries = vec![
        ("summary.md".to_owned(), request.summary_markdown.clone()),
        ("diagnostics.json".to_owned(), request.diagnostics_json.clone()),
    ];
    if let Some(comparison) = &request.comparison_json {
        entries.push(("comparison.json".to_owned(), comparison.clone()));
    }
    let mut files = entries.iter().map(|(name, _)| name.clone()).collect::<Vec<_>>();
    files.push("manifest.json".into());
    let manifest = serde_json::to_string_pretty(&Manifest {
        pack_version: "palguard.support-pack.v1",
        palguard_version: env!("CARGO_PKG_VERSION"),
        generated_at_unix,
        files: &files,
        safety_notice: SAFETY_NOTICE,
    })
    .map_err(|_| "SUPPORT_PACK_BUILD_FAILED".to_string())?;
    entries.push(("manifest.json".into(), manifest));
    let mut bytes = std::io::Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut bytes);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, content) in &entries {
            writer
                .start_file(name.as_str(), options)
                .and_then(|_| writer.write_all(content.as_bytes()).map_err(Into::into))
                .map_err(|_| "SUPPORT_PACK_BUILD_FAILED".to_string())?;
        }
        writer
            .finish()
            .map_err(|_| "SUPPORT_PACK_BUILD_FAILED".to_string())?;
    }
    Ok((bytes.into_inner(), files))
}

fn write_pack(directory: &Path, bytes: &[u8], generated_at_unix: u64) -> Result<String, String> {
    for attempt in 0..8_u8 {
        let counter = PACK_COUNTER.fetch_add(1, Ordering::Relaxed);
        let filename =
            format!("palguard-support-pack-{generated_at_unix}-{counter}-{attempt}.zip");
        let mut file = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(directory.join(&filename))
        {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return Err("SUPPORT_PACK_WRITE_FAILED".into()),
        };
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| "SUPPORT_PACK_WRITE_FAILED".to_string())?;
        return Ok(filename);
    }
    Err("SUPPORT_PACK_WRITE_FAILED".into())
}

#[tauri::command(rename = "export_support_pack")]
pub(crate) fn export_support_pack_command<R: Runtime>(
    app: AppHandle<R>,
    request: SupportPackRequest,
) -> Result<SupportPackResponse, String> {
    let now = crate::app_metadata::unix_now();
    let (bytes, files) = build_zip(&request, now)?;
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|_| "APP_DATA_UNAVAILABLE".to_string())?;
    let directory = crate::app_metadata::directory_chain(&app_data, &[crate::REPORT_DIRECTORY], true)?
        .ok_or_else(|| "METADATA_STATE_UNSAFE".to_string())?;
    let filename = write_pack(&directory, &bytes, now)?;
    Ok(SupportPackResponse { filename, files })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn request(markdown: &str, json: &str) -> SupportPackRequest {
        SupportPackRequest {
            summary_markdown: markdown.into(),
            diagnostics_json: json.into(),
            comparison_json: None,
        }
    }

    #[test]
    fn redaction_is_enforced_in_backend() {
        // A normal redacted report still passes.
        let markdown = "# PalGuard Diagnostic Report\n\n- Path: `Pal\\Content\\Paks\\A_P.pak`\n- 有効/無効 · enabled / disabled\n- Source: https://github.com/NaN-De-NaN/PalGuard-Releases/releases\n- [absolute path redacted]\n\nThis report records observed diagnostic evidence only. It does not establish MOD ownership, runtime enablement, compatibility certainty, safe-to-delete authority, or mutation authorization.";
        let json = r#"{"reportVersion":"palguard.diagnostic-report.v1","scan":{"items":[{"id":"manual-pak:pal\\content\\paks\\a_p.pak","relativePath":"Pal\\Content\\Paks\\A_P.pak","evidenceSummary":"observed"}]},"safetyNotice":"It does not establish mutation authorization."}"#;
        assert!(validate(&request(markdown, json)).is_ok());
        // Ordinary wording around the same words still passes.
        assert!(validate(&request("See the API documentation for details.", "{}")).is_ok());
        assert!(validate(&request("ok", r#"{"note":"API key: abc123"}"#)).is_err());

        let rejected_markdown = [
            "C:\\Users\\me\\Palworld",
            "\\\\server\\share\\Palworld",
            "//server/share/Palworld",
            "see /root/.config/token.json",
            "(/tmp/palguard/x)",
            "path=/home/me/x",
            "~/palworld",
            "file:///C:/x",
            "token: abc123",
            "token=abc123",
            "my secret is x",
            "password hunter2",
            "credential store",
            "Authorization: Basic eDp5",
            "Bearer abc",
            "approvalDigest abc",
            "ghp_abcdef",
            "API key: abc123",
            "api key = abc123",
            "Api Key: abc123",
            "API  Key:abc123",
            "api_key: x",
            "api-key=x",
            "apikey x",
        ];
        for markdown in rejected_markdown {
            assert!(validate(&request(markdown, "{}")).is_err(), "{markdown}");
        }
        let rejected_json = [
            r#"{"path":"/root/.config/token.json","token":"abc123"}"#,
            r#"{"token":"abc123"}"#,
            r#"{"p":"/tmp/x"}"#,
            r#"{"p":"C:\\Users\\me"}"#,
            r#"{"p":"\\\\server\\share"}"#,
            r#"{"nested":[{"clientSecret":"x"}]}"#,
            r#"{"password":"x"}"#,
            r#"{"credentials":{}}"#,
            r#"{"authorization":"Basic x"}"#,
            r#"{"approvalDigest":"abc"}"#,
            r#"{"note":"api_key=1"}"#,
            "not json",
        ];
        for json in rejected_json {
            assert!(validate(&request("ok", json)).is_err(), "{json}");
        }
        assert!(validate(&request("", "{}")).is_err());
        let mut with_comparison = request("ok", "{}");
        with_comparison.comparison_json = Some(r#"{"itemRef":"/root/x"}"#.into());
        assert!(validate(&with_comparison).is_err());
    }

    #[test]
    fn pack_contains_exactly_the_bounded_files() {
        let (bytes, files) = build_zip(&request("# Summary", r#"{"reportVersion":"x"}"#), 5).unwrap();
        assert_eq!(files, vec!["summary.md", "diagnostics.json", "manifest.json"]);
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
        assert_eq!(archive.len(), 3);
        let mut text = String::new();
        archive
            .by_name("summary.md")
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "# Summary");
    }
}
