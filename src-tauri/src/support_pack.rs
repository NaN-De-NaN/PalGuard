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

/// Returns the first sensitive-looking pattern found in one text value.
pub(crate) fn sensitive_pattern(text: &str) -> Option<&'static str> {
    let bytes = text.as_bytes();
    if (0..bytes.len()).any(|index| is_drive_path_at(bytes, index)) {
        return Some("ABSOLUTE_PATH");
    }
    if text.contains("\\\\") {
        return Some("UNC_PATH");
    }
    let lower = text.to_ascii_lowercase();
    for (needle, code) in [
        ("ghp_", "CREDENTIAL_LIKE"),
        ("gho_", "CREDENTIAL_LIKE"),
        ("ghs_", "CREDENTIAL_LIKE"),
        ("github_pat_", "CREDENTIAL_LIKE"),
        ("authorization:", "CREDENTIAL_LIKE"),
        ("bearer ", "CREDENTIAL_LIKE"),
        ("approvaldigest", "AUTHORITY_TOKEN"),
        ("/users/", "ABSOLUTE_PATH"),
        ("/home/", "ABSOLUTE_PATH"),
    ] {
        if lower.contains(needle) {
            return Some(code);
        }
    }
    None
}

fn check_json(value: &serde_json::Value) -> Option<&'static str> {
    match value {
        serde_json::Value::String(text) => sensitive_pattern(text),
        serde_json::Value::Array(values) => values.iter().find_map(check_json),
        serde_json::Value::Object(map) => map
            .iter()
            .find_map(|(key, value)| sensitive_pattern(key).or_else(|| check_json(value))),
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
        assert!(validate(&request("# ok Pal\\Content\\Paks\\A.pak https://x", r#"{"a":"Pal\\Content"}"#)).is_ok());
        for (markdown, json) in [
            ("C:\\Users\\me\\Palworld", "{}"),
            ("ok", r#"{"p":"D:\\steam\\Palworld"}"#),
            ("\\\\server\\share", "{}"),
            ("token ghp_abcdef", "{}"),
            ("ok", r#"{"approvalDigest":"abc"}"#),
            ("ok", "not json"),
            ("", "{}"),
        ] {
            assert!(validate(&request(markdown, json)).is_err(), "{markdown} {json}");
        }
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
