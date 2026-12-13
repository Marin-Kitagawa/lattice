//! Checking and installing releases from GitHub without a server in between.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::files::quiet;

pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");
const REPO: &str = "Marin-Kitagawa/lattice";

#[derive(Clone, Debug)]
pub(crate) struct Update {
    pub version: String,
    pub notes: String,
    pub url: String,
    pub asset: String,
    pub size: u64,
}

pub(crate) fn check() -> Result<Option<Update>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let output = quiet(Command::new("curl"))
        .args([
            "--silent",
            "--show-error",
            "--location",
            "--max-time",
            "25",
            "-H",
            "User-Agent: lattice-updater",
            "-H",
            "Accept: application/vnd.github+json",
            &url,
        ])
        .output()
        .map_err(|_| "curl is not available on this machine".to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let value: Value =
        serde_json::from_slice(&output.stdout).map_err(|_| "GitHub sent an unreadable answer".to_string())?;
    let tag = value
        .get("tag_name")
        .and_then(Value::as_str)
        .ok_or_else(|| "GitHub did not send a release tag".to_string())?;
    let version = tag.trim_start_matches('v').to_string();
    if !is_newer(&version, VERSION) {
        return Ok(None);
    }
    let suffix = asset_suffix();
    let asset = value
        .get("assets")
        .and_then(Value::as_array)
        .and_then(|assets| {
            assets.iter().find(|asset| {
                asset
                    .get("name")
                    .and_then(Value::as_str)
                    .map(|name| name.ends_with(suffix))
                    .unwrap_or(false)
            })
        })
        .ok_or_else(|| format!("This release has no {suffix} build"))?;
    let name = asset
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("lattice-update")
        .to_string();
    let url = asset
        .get("browser_download_url")
        .and_then(Value::as_str)
        .ok_or_else(|| "The release asset has no download URL".to_string())?
        .to_string();
    let size = asset.get("size").and_then(Value::as_u64).unwrap_or(0);
    let notes = value
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    Ok(Some(Update {
        version,
        notes,
        url,
        asset: name,
        size,
    }))
}

/// Download, unpack and hand over to a tiny restart helper.
pub(crate) fn install(update: &Update) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = current
        .parent()
        .ok_or_else(|| "The executable has no folder".to_string())?;
    let probe = dir.join(".lattice-update-probe");
    std::fs::write(&probe, b"probe")
        .map_err(|_| "The Lattice folder is not writable. Move it somewhere writable.".to_string())?;
    let _ = std::fs::remove_file(&probe);

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let work = std::env::temp_dir().join(format!("lattice-update-{stamp}"));
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let archive = work.join(&update.asset);
    let downloaded = quiet(Command::new("curl"))
        .args([
            "--silent",
            "--show-error",
            "--location",
            "--fail",
            "--max-time",
            "300",
            "-o",
            &archive.to_string_lossy(),
            &update.url,
        ])
        .status()
        .map_err(|_| "curl is not available on this machine".to_string())?;
    if !downloaded.success() {
        return Err("The update download failed".into());
    }
    if std::fs::metadata(&archive).map(|m| m.len()).unwrap_or(0) == 0 {
        return Err("The update download was empty".into());
    }

    extract(&archive, &work)?;
    let fresh = find_exe(&work).ok_or_else(|| "The archive did not contain a Lattice binary".to_string())?;

    #[cfg(windows)]
    {
        let helper_dir = std::env::temp_dir().join(format!("lattice-restart-{stamp}"));
        std::fs::create_dir_all(&helper_dir).map_err(|e| e.to_string())?;
        let staged = helper_dir.join("lattice-new.exe");
        std::fs::copy(&fresh, &staged).map_err(|e| e.to_string())?;
        let helper = helper_dir.join("restart.cmd");
        let image = current
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "lattice.exe".into());
        let script = format!(
            "@echo off\r\n\
             setlocal EnableDelayedExpansion\r\n\
             timeout /t 3 /nobreak >nul\r\n\
             set tries=0\r\n\
             :retry\r\n\
             taskkill /IM \"{image}\" /F >nul 2>&1\r\n\
             move /Y \"{}\" \"{}\" >nul 2>&1\r\n\
             if errorlevel 1 (\r\n\
               set /a tries+=1\r\n\
               if !tries! GEQ 30 goto giveup\r\n\
               timeout /t 1 /nobreak >nul\r\n\
               goto retry\r\n\
             )\r\n\
             start \"\" \"{}\"\r\n\
             del \"%~f0\"\r\n\
             exit /b\r\n\
             :giveup\r\n\
             start \"\" \"{}\"\r\n\
             del \"%~f0\"\r\n",
            staged.display(),
            current.display(),
            current.display(),
            current.display()
        );
        std::fs::write(&helper, script).map_err(|e| e.to_string())?;
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        Command::new("cmd")
            .args(["/C", &helper.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    #[cfg(not(windows))]
    {
        let staged = dir.join(".lattice-update-new");
        std::fs::copy(&fresh, &staged).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut permissions = std::fs::metadata(&staged)
                .map_err(|e| e.to_string())?
                .permissions();
            permissions.set_mode(0o755);
            std::fs::set_permissions(&staged, permissions).map_err(|e| e.to_string())?;
        }
        std::fs::rename(&staged, &current).map_err(|e| e.to_string())?;
        Command::new(&current).spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn extract(archive: &Path, dir: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        let tar = quiet(Command::new("tar"))
            .args(["-xf", &archive.to_string_lossy(), "-C", &dir.to_string_lossy()])
            .status();
        if matches!(tar, Ok(status) if status.success()) {
            return Ok(());
        }
        let status = quiet(Command::new("powershell"))
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
                    archive.display(),
                    dir.display()
                ),
            ])
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("Could not unpack the update".into())
        }
    }
    #[cfg(target_os = "macos")]
    {
        let status = quiet(Command::new("unzip"))
            .args(["-q", "-o", &archive.to_string_lossy(), "-d", &dir.to_string_lossy()])
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("Could not unpack the update".into())
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let status = quiet(Command::new("tar"))
            .args(["-xzf", &archive.to_string_lossy(), "-C", &dir.to_string_lossy()])
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("Could not unpack the update".into())
        }
    }
}

fn find_exe(dir: &Path) -> Option<PathBuf> {
    let wanted = if cfg!(windows) { "lattice.exe" } else { "lattice" };
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.file_name().and_then(|n| n.to_str()) == Some(wanted) {
                return Some(path);
            }
            if path.is_dir() {
                if let Some(found) = find_exe(&path) {
                    return Some(found);
                }
            }
        }
    }
    None
}

fn asset_suffix() -> &'static str {
    if cfg!(windows) {
        "-windows-x86_64.zip"
    } else if cfg!(target_os = "macos") {
        "-macos-universal.zip"
    } else if std::env::consts::ARCH == "aarch64" && std::env::var("TERMUX_VERSION").is_ok() {
        "-android-arm64-termux.tar.gz"
    } else {
        "-linux-x86_64.tar.gz"
    }
}

fn is_newer(candidate: &str, current: &str) -> bool {
    version_parts(candidate) > version_parts(current)
}

fn version_parts(value: &str) -> (u64, u64, u64) {
    let mut parts = value.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|p| p.parse().ok()).unwrap_or(0);
    let patch = parts
        .next()
        .and_then(|p| p.split('-').next())
        .and_then(|p| p.parse().ok())
        .unwrap_or(0);
    (major, minor, patch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_numerically() {
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(is_newer("v0.7.0", "0.6.2"));
        assert!(!is_newer("0.6.2", "0.6.2"));
        assert!(!is_newer("0.6.1", "0.6.2"));
        assert_eq!(version_parts("v1.2.3-beta.1"), (1, 2, 3));
    }
}
