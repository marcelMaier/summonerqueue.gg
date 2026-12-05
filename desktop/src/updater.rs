use std::path::PathBuf;

use serde::{Deserialize, Serialize};

const REPO_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/marcelMaier/summonerqueue.gg/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub auto_check_updates: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            auto_check_updates: true,
        }
    }
}

fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok()?.parent().map(PathBuf::from))?;
    Some(base.join("SummonerQueue").join("config.json"))
}

pub fn load_config() -> AppConfig {
    let Some(path) = config_path() else {
        return AppConfig::default();
    };
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_config(cfg: &AppConfig) {
    if let Some(path) = config_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(cfg) {
            let _ = std::fs::write(path, json);
        }
    }
}

/// Removes the renamed `.exe.old` left over from a previous in-place update.
pub fn cleanup_old_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let old = exe.with_extension("exe.old");
        if old.exists() {
            let _ = std::fs::remove_file(old);
        }
    }
}

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub version: String,
    pub html_url: String,
    pub download_url: Option<String>,
}

#[derive(Debug, Clone)]
pub enum UpdateState {
    Idle,
    Available(UpdateInfo),
    Downloading(String),
    Error(String),
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

pub async fn check_for_update() -> Option<UpdateInfo> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("SummonerQueue/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .ok()?;

    let resp = client.get(REPO_LATEST_RELEASE_API).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }

    let release: GitHubRelease = resp.json().await.ok()?;
    let latest = release.tag_name.trim_start_matches('v').to_string();
    let current = env!("CARGO_PKG_VERSION");

    if is_newer(&latest, current) {
        let download_url = release
            .assets
            .into_iter()
            .find(|a| a.name.ends_with(".exe"))
            .map(|a| a.browser_download_url);

        Some(UpdateInfo {
            version: release.tag_name,
            html_url: release.html_url,
            download_url,
        })
    } else {
        None
    }
}

/// Defender-friendly in-place Windows update:
/// Downloads the new `.exe` next to the current binary, validates its PE header,
/// renames the running `.exe` to `.exe.old`, moves the new `.exe` into place,
/// and relaunches cleanly without any shell/PowerShell/batch scripts.
pub async fn download_and_install(download_url: &str) -> Result<(), String> {
    let current_exe =
        std::env::current_exe().map_err(|e| format!("Pfad nicht ermittelbar: {e}"))?;
    let parent = current_exe
        .parent()
        .ok_or_else(|| "Ungültiger Programm-Pfad".to_string())?;

    let client = reqwest::Client::builder()
        .user_agent(concat!("SummonerQueue/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("HTTP-Client Fehler: {e}"))?;

    let resp = client
        .get(download_url)
        .send()
        .await
        .map_err(|e| format!("Download fehlgeschlagen: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub Download HTTP {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Daten konnten nicht gelesen werden: {e}"))?;

    // Verify PE ("MZ") header and reasonable binary size
    if bytes.len() < 100_000 || &bytes[..2] != b"MZ" {
        return Err("Heruntergeladene Datei ist keine gültige Windows-Anwendung.".into());
    }

    let new_path = parent.join("SummonerQueue.update.exe");
    let old_path = current_exe.with_extension("exe.old");

    std::fs::write(&new_path, &bytes)
        .map_err(|e| format!("Schreiben fehlgeschlagen (Ordner schreibgeschützt?): {e}"))?;

    if old_path.exists() {
        let _ = std::fs::remove_file(&old_path);
    }

    // Rename running executable (allowed on Windows!) and swap in the new binary
    std::fs::rename(&current_exe, &old_path)
        .map_err(|e| format!("Alte Version konnte nicht ersetzt werden: {e}"))?;

    if let Err(e) = std::fs::rename(&new_path, &current_exe) {
        let _ = std::fs::rename(&old_path, &current_exe);
        return Err(format!("Neue Version konnte nicht aktiviert werden: {e}"));
    }

    // Relaunch updated binary and exit current process
    std::process::Command::new(&current_exe)
        .spawn()
        .map_err(|e| format!("Neustart fehlgeschlagen: {e}"))?;

    std::process::exit(0);
}

fn is_newer(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let mut parts = s.split('.').filter_map(|p| p.parse::<u32>().ok());
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    };
    parse(latest) > parse(current)
}
