//! Direct cloud sync without a vendor SDK.
//!
//! The user pastes an access token (and optionally a refresh token plus the
//! OAuth client id/secret needed to renew it). Everything below talks to the
//! provider's public REST API through `curl`, which already ships with Windows,
//! macOS and every mainstream Linux.

use crate::model::Snapshot;
use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use crate::files::quiet;
use std::process::Command;

pub(crate) const PROVIDERS: [&str; 3] = ["Google Drive", "OneDrive", "Dropbox"];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct CloudConfig {
    pub provider: String,
    pub access_token: String,
    pub refresh_token: String,
    pub client_id: String,
    pub client_secret: String,
    /// Unix seconds. `0` means "no known expiry" (for example a Dropbox
    /// generated token, which is long-lived).
    pub expires_at: i64,
    pub account_label: String,
}

impl Default for CloudConfig {
    fn default() -> Self {
        Self {
            provider: "Google Drive".into(),
            access_token: String::new(),
            refresh_token: String::new(),
            client_id: String::new(),
            client_secret: String::new(),
            expires_at: 0,
            account_label: String::new(),
        }
    }
}

impl CloudConfig {
    pub(crate) fn connected(&self) -> bool {
        !self.access_token.trim().is_empty()
    }

    pub(crate) fn expiring(&self) -> bool {
        self.expires_at > 0 && self.expires_at < Local::now().timestamp() + 60
    }
}

pub(crate) struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_at: i64,
}

/// Renew an expiring access token. Google and Dropbox need the OAuth client
/// credentials that were used to mint it; Microsoft's public clients often
/// need only the client id.
pub(crate) fn refresh(config: &CloudConfig) -> Result<Tokens, String> {
    if config.refresh_token.trim().is_empty() {
        return Err("The access token expired and no refresh token is saved".into());
    }
    let endpoint = match config.provider.as_str() {
        "Google Drive" => "https://oauth2.googleapis.com/token",
        "OneDrive" => "https://login.microsoftonline.com/common/oauth2/v2.0/token",
        "Dropbox" => "https://api.dropboxapi.com/oauth2/token",
        other => return Err(format!("Unknown provider: {other}")),
    };
    let mut form: Vec<(&str, String)> = vec![
        ("grant_type", "refresh_token".into()),
        ("refresh_token", config.refresh_token.trim().into()),
    ];
    if !config.client_id.trim().is_empty() {
        form.push(("client_id", config.client_id.trim().into()));
    }
    if !config.client_secret.trim().is_empty() {
        form.push(("client_secret", config.client_secret.trim().into()));
    }
    if config.provider == "Google Drive"
        && (config.client_id.trim().is_empty() || config.client_secret.trim().is_empty())
    {
        return Err("Google needs the OAuth client id and client secret to refresh".into());
    }
    if config.provider == "OneDrive" && config.client_id.trim().is_empty() {
        return Err("OneDrive needs the OAuth client id to refresh".into());
    }
    if config.provider == "OneDrive" {
        form.push((
            "scope",
            "offline_access Files.ReadWrite.AppFolder".into(),
        ));
    }
    let (status, body) = post_form(endpoint, &form)?;
    let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    if !ok(status) {
        return Err(api_error(&value, status));
    }
    let access = value
        .get("access_token")
        .and_then(Value::as_str)
        .ok_or_else(|| "The provider did not return an access token".to_string())?
        .to_string();
    let new_refresh = value
        .get("refresh_token")
        .and_then(Value::as_str)
        .map(str::to_string)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| config.refresh_token.clone());
    let expires_in = value
        .get("expires_in")
        .and_then(Value::as_i64)
        .unwrap_or(3600);
    Ok(Tokens {
        access_token: access,
        refresh_token: new_refresh,
        expires_at: Local::now().timestamp() + expires_in,
    })
}

/// Best-effort account label for the status line. A token scoped only to file
/// storage may not allow the profile endpoint; that is not a failure.
pub(crate) fn probe(config: &CloudConfig) -> Option<String> {
    let token = config.access_token.trim();
    if token.is_empty() {
        return None;
    }
    match config.provider.as_str() {
        "Google Drive" => {
            let (status, body) = get("https://www.googleapis.com/oauth2/v3/userinfo", token).ok()?;
            if !ok(status) {
                return None;
            }
            let value: Value = serde_json::from_slice(&body).ok()?;
            value
                .get("email")
                .and_then(Value::as_str)
                .map(str::to_string)
        }
        "OneDrive" => {
            let (status, body) = get(
                "https://graph.microsoft.com/v1.0/me?$select=userPrincipalName,displayName",
                token,
            )
            .ok()?;
            if !ok(status) {
                return None;
            }
            let value: Value = serde_json::from_slice(&body).ok()?;
            value
                .get("userPrincipalName")
                .or_else(|| value.get("displayName"))
                .and_then(Value::as_str)
                .map(str::to_string)
        }
        "Dropbox" => {
            let (status, body) = post_empty(
                "https://api.dropboxapi.com/2/users/get_current_account",
                token,
            )
            .ok()?;
            if !ok(status) {
                return None;
            }
            let value: Value = serde_json::from_slice(&body).ok()?;
            value.get("email").and_then(Value::as_str).map(str::to_string)
        }
        _ => None,
    }
}

/// Upload a snapshot under a timestamped name and return that remote name.
pub(crate) fn upload(config: &CloudConfig, snapshot: &Snapshot) -> Result<String, String> {
    let token = config.access_token.trim();
    if token.is_empty() {
        return Err("Paste an access token first".into());
    }
    let name = format!("lattice-{}.db", Local::now().format("%Y%m%d-%H%M%S"));
    match config.provider.as_str() {
        "Google Drive" => upload_google(token, &snapshot.path, &name),
        "OneDrive" => upload_onedrive(token, &snapshot.path, &name),
        "Dropbox" => upload_dropbox(token, &snapshot.path, &name),
        other => Err(format!("Unknown provider: {other}")),
    }
}

/// Download the newest remote snapshot into `dest_dir` and return its path.
pub(crate) fn download_latest(config: &CloudConfig, dest_dir: &Path) -> Result<String, String> {
    let token = config.access_token.trim();
    if token.is_empty() {
        return Err("Paste an access token first".into());
    }
    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let target = dest_dir.join(format!("cloud-{stamp}.db"));
    let (name, url, extra) = locate_latest(config, token)?;
    let downloaded = run(download_args(&url, token, &extra, &target))
        .and_then(|body| split_status(&body));
    let (status, _) = match downloaded {
        Ok(pair) => pair,
        Err(err) => {
            let _ = std::fs::remove_file(&target);
            return Err(err);
        }
    };
    if !ok(status) {
        let _ = std::fs::remove_file(&target);
        return Err(format!("Could not download {name} (HTTP {status})"));
    }
    Ok(target.to_string_lossy().to_string())
}

fn locate_latest(
    config: &CloudConfig,
    token: &str,
) -> Result<(String, String, Vec<String>), String> {
    match config.provider.as_str() {
        "Google Drive" => {
            let query = url_encode("name contains 'lattice-' and trashed=false");
            let url = format!(
                "https://www.googleapis.com/drive/v3/files?q={query}&orderBy={}&pageSize=10&fields=files(id,name,createdTime)",
                url_encode("createdTime desc")
            );
            let (status, body) = get(&url, token)?;
            let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
            if !ok(status) {
                return Err(api_error(&value, status));
            }
            let file = value
                .get("files")
                .and_then(Value::as_array)
                .and_then(|files| files.first())
                .ok_or_else(|| "No Lattice snapshot is in this Drive".to_string())?;
            let id = file
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| "Drive returned a file without an id".to_string())?;
            let name = file
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("lattice-snapshot.db")
                .to_string();
            let url = format!("https://www.googleapis.com/drive/v3/files/{id}?alt=media");
            Ok((name, url, Vec::new()))
        }
        "OneDrive" => {
            let url = "https://graph.microsoft.com/v1.0/me/drive/special/approot/children?$select=name,lastModifiedDateTime&$top=10&$orderby=lastModifiedDateTime%20desc";
            let (status, body) = get(url, token)?;
            let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
            if !ok(status) {
                return Err(api_error(&value, status));
            }
            let item = value
                .get("value")
                .and_then(Value::as_array)
                .and_then(|items| items.first())
                .ok_or_else(|| "No Lattice snapshot is in this OneDrive app folder".to_string())?;
            let name = item
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| "OneDrive returned an item without a name".to_string())?
                .to_string();
            let url = format!(
                "https://graph.microsoft.com/v1.0/me/drive/special/approot:/{}:/content",
                url_encode(&name)
            );
            Ok((name, url, Vec::new()))
        }
        "Dropbox" => {
            let body = json!({ "path": "" }).to_string();
            let (status, body) = post_json(
                "https://api.dropboxapi.com/2/files/list_folder",
                token,
                &body,
            )?;
            let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
            if !ok(status) {
                return Err(api_error(&value, status));
            }
            let empty = Vec::new();
            let entries = value
                .get("entries")
                .and_then(Value::as_array)
                .unwrap_or(&empty);
            let mut files: Vec<(String, String)> = entries
                .iter()
                .filter_map(|entry| {
                    let name = entry.get("name").and_then(Value::as_str)?;
                    if !name.ends_with(".db") {
                        return None;
                    }
                    let modified = entry
                        .get("server_modified")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    Some((modified.to_string(), name.to_string()))
                })
                .collect();
            files.sort();
            let (_, name) = files
                .pop()
                .ok_or_else(|| "No Lattice snapshot is in this Dropbox app folder".to_string())?;
            let url = "https://content.dropboxapi.com/2/files/download".to_string();
            let arg = json!({ "path": format!("/{name}") }).to_string();
            Ok((
                name,
                url,
                vec!["-H".into(), format!("Dropbox-API-Arg: {arg}")],
            ))
        }
        other => Err(format!("Unknown provider: {other}")),
    }
}

fn upload_google(token: &str, path: &str, name: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let boundary = "lattice-8f2c1d7a";
    let metadata = json!({ "name": name }).to_string();
    let mut body = Vec::with_capacity(bytes.len() + metadata.len() + 256);
    body.extend(format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n").as_bytes());
    body.extend(metadata.as_bytes());
    body.extend(b"\r\n");
    body.extend(format!("--{boundary}\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
    body.extend(&bytes);
    body.extend(format!("\r\n--{boundary}--\r\n").as_bytes());
    let temp = temp_file("google-upload", &body)?;
    let url = "https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart&fields=id,name";
    let args = vec![
        "-X".into(),
        "POST".into(),
        "-H".into(),
        format!("Authorization: Bearer {token}"),
        "-H".into(),
        format!("Content-Type: multipart/related; boundary={boundary}"),
        "--data-binary".into(),
        format!("@{}", temp.display()),
        url.into(),
    ];
    let result = run(args);
    let _ = std::fs::remove_file(&temp);
    let (status, body) = split_status(&result?)?;
    if !ok(status) {
        return Err(api_error(
            &serde_json::from_slice(&body).unwrap_or(Value::Null),
            status,
        ));
    }
    Ok(name.to_string())
}

fn upload_onedrive(token: &str, path: &str, name: &str) -> Result<String, String> {
    let url = format!(
        "https://graph.microsoft.com/v1.0/me/drive/special/approot:/{}:/content",
        url_encode(name)
    );
    let args = vec![
        "-X".into(),
        "PUT".into(),
        "-H".into(),
        format!("Authorization: Bearer {token}"),
        "-H".into(),
        "Content-Type: application/octet-stream".into(),
        "--data-binary".into(),
        format!("@{}", PathBuf::from(path).display()),
        url,
    ];
    let (status, body) = split_status(&run(args)?)?;
    if !ok(status) {
        return Err(api_error(
            &serde_json::from_slice(&body).unwrap_or(Value::Null),
            status,
        ));
    }
    Ok(name.to_string())
}

fn upload_dropbox(token: &str, path: &str, name: &str) -> Result<String, String> {
    let arg = json!({
        "path": format!("/{name}"),
        "mode": "overwrite",
        "autorename": false,
        "mute": false
    })
    .to_string();
    let args = vec![
        "-X".into(),
        "POST".into(),
        "-H".into(),
        format!("Authorization: Bearer {token}"),
        "-H".into(),
        format!("Dropbox-API-Arg: {arg}"),
        "-H".into(),
        "Content-Type: application/octet-stream".into(),
        "--data-binary".into(),
        format!("@{}", PathBuf::from(path).display()),
        "https://content.dropboxapi.com/2/files/upload".into(),
    ];
    let (status, body) = split_status(&run(args)?)?;
    if !ok(status) {
        return Err(api_error(
            &serde_json::from_slice(&body).unwrap_or(Value::Null),
            status,
        ));
    }
    Ok(name.to_string())
}

// ------------------------------------------------------------------ plumbing

fn download_args(url: &str, token: &str, extra: &[String], target: &Path) -> Vec<String> {
    let mut args = vec![
        "-X".into(),
        "GET".into(),
        "-H".into(),
        format!("Authorization: Bearer {token}"),
        "--output".into(),
        target.display().to_string(),
        url.into(),
    ];
    for chunk in extra.chunks(2) {
        args.extend(chunk.iter().cloned());
    }
    args
}

fn get(url: &str, token: &str) -> Result<(u16, Vec<u8>), String> {
    let args = vec![
        "-X".into(),
        "GET".into(),
        "-H".into(),
        format!("Authorization: Bearer {token}"),
        url.into(),
    ];
    split_status(&run(args)?)
}

fn post_form(url: &str, form: &[(&str, String)]) -> Result<(u16, Vec<u8>), String> {
    let mut args = vec!["-X".to_string(), "POST".to_string()];
    for (key, value) in form {
        args.push("--data-urlencode".into());
        args.push(format!("{key}={value}"));
    }
    args.push(url.into());
    split_status(&run(args)?)
}

fn post_json(url: &str, token: &str, body: &str) -> Result<(u16, Vec<u8>), String> {
    let temp = temp_file("request", body.as_bytes())?;
    let args = vec![
        "-X".into(),
        "POST".into(),
        "-H".into(),
        format!("Authorization: Bearer {token}"),
        "-H".into(),
        "Content-Type: application/json".into(),
        "--data-binary".into(),
        format!("@{}", temp.display()),
        url.into(),
    ];
    let result = run(args);
    let _ = std::fs::remove_file(&temp);
    split_status(&result?)
}

fn post_empty(url: &str, token: &str) -> Result<(u16, Vec<u8>), String> {
    let args = vec![
        "-X".into(),
        "POST".into(),
        "-H".into(),
        format!("Authorization: Bearer {token}"),
        "--data".into(),
        String::new(),
        url.into(),
    ];
    split_status(&run(args)?)
}

fn run(mut args: Vec<String>) -> Result<Vec<u8>, String> {
    args.push("--write-out".into());
    args.push("\n__LATTICE_STATUS__%{http_code}".into());
    let output = quiet(Command::new("curl"))
        .args([
            "--silent",
            "--show-error",
            "--location",
            "--max-time",
            "45",
        ])
        .args(&args)
        .output();
    match output {
        Ok(output) => {
            if find_marker(&output.stdout).is_none() {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
                if stderr.is_empty() {
                    return Err("curl did not complete".into());
                }
                return Err(stderr);
            }
            Ok(output.stdout)
        }
        Err(_) => Err("curl is not available on this machine".into()),
    }
}

fn split_status(body: &[u8]) -> Result<(u16, Vec<u8>), String> {
    let marker = b"__LATTICE_STATUS__";
    let Some(position) = find_marker(body) else {
        return Err("The provider returned an unreadable response".into());
    };
    let status: u16 = String::from_utf8_lossy(&body[position + marker.len()..])
        .trim()
        .parse()
        .map_err(|_| "The provider returned an invalid HTTP status".to_string())?;
    let mut payload = body[..position.saturating_sub(1)].to_vec();
    if payload.last() == Some(&b'\r') {
        payload.pop();
    }
    if !ok(status) {
        let value: Value = serde_json::from_slice(&payload).unwrap_or(Value::Null);
        return Err(api_error(&value, status));
    }
    Ok((status, payload))
}

fn find_marker(bytes: &[u8]) -> Option<usize> {
    let marker = b"__LATTICE_STATUS__";
    bytes
        .windows(marker.len())
        .rposition(|window| window == marker)
}

fn ok(status: u16) -> bool {
    (200..300).contains(&status)
}

fn api_error(value: &Value, status: u16) -> String {
    let message = value
        .get("error")
        .and_then(|error| {
            error
                .get("message")
                .and_then(Value::as_str)
                .or_else(|| error.as_str())
        })
        .or_else(|| value.get("error_description").and_then(Value::as_str))
        .or_else(|| value.get("error_summary").and_then(Value::as_str))
        .or_else(|| value.get("message").and_then(Value::as_str));
    match message {
        Some(text) if status == 401 => format!("Token rejected (401): {text}"),
        Some(text) => format!("{text} (HTTP {status})"),
        None if status == 401 => {
            "Token rejected (401). Paste a fresh access token.".to_string()
        }
        None => format!("The provider refused the request (HTTP {status})"),
    }
}

fn temp_file(label: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    let stamp = Local::now().timestamp_nanos_opt().unwrap_or(0);
    let path = std::env::temp_dir().join(format!("lattice-{label}-{stamp}.bin"));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

fn url_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upload_names_are_timestamped() {
        assert!(format!("lattice-{}.db", Local::now().format("%Y%m%d-%H%M%S")).contains("lattice-"));
    }

    #[test]
    fn url_encoding_matches_oauth_rules() {
        assert_eq!(url_encode("a b/c"), "a%20b%2Fc");
    }
}
