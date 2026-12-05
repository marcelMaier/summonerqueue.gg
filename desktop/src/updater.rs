use std::path::PathBuf;

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

const REPO_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/marcelMaier/summonerqueue.gg/releases/latest";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default = "generate_token")]
    pub pairing_token: String,
    #[serde(default = "Lang::detect_system")]
    pub language: Lang,
}

fn default_true() -> bool {
    true
}

pub fn generate_token() -> String {
    let mut rng = rand::thread_rng();
    format!("{:06}", rng.gen_range(100_000..999_999))
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            auto_check_updates: true,
            pairing_token: generate_token(),
            language: Lang::detect_system(),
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
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&content) {
            if cfg.pairing_token.trim().is_empty() {
                cfg.pairing_token = generate_token();
                save_config(&cfg);
            }
            return cfg;
        }
    }
    let cfg = AppConfig::default();
    save_config(&cfg);
    cfg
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

/// Pure Win32 Registry autostart check (HKCU\Software\Microsoft\Windows\CurrentVersion\Run)
#[cfg(windows)]
pub fn is_autostart_enabled() -> bool {
    use windows::core::w;
    use windows::Win32::System::Registry::{RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ};

    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_ok()
        {
            let exists = RegQueryValueExW(hkey, w!("SummonerQueue"), None, None, None, None).is_ok();
            let _ = RegCloseKey(hkey);
            return exists;
        }
    }
    false
}

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> bool {
    false
}

/// Enables or disables Windows Autostart cleanly via HKCU\...\Run (no admin, no shell commands)
#[cfg(windows)]
pub fn set_autostart_enabled(enabled: bool) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
        KEY_WRITE, REG_SZ,
    };

    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            0,
            KEY_WRITE,
            &mut hkey,
        )
        .is_err()
        {
            return false;
        }

        let ok = if enabled {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\"", exe.display());
                let wide: Vec<u16> = std::ffi::OsStr::new(&cmd)
                    .encode_wide()
                    .chain(std::iter::once(0))
                    .collect();
                let bytes = std::slice::from_raw_parts(
                    wide.as_ptr() as *const u8,
                    wide.len() * std::mem::size_of::<u16>(),
                );
                RegSetValueExW(hkey, w!("SummonerQueue"), 0, REG_SZ, Some(bytes)).is_ok()
            } else {
                false
            }
        } else {
            let _ = RegDeleteValueW(hkey, w!("SummonerQueue"));
            true
        };

        let _ = RegCloseKey(hkey);
        ok
    }
}

#[cfg(not(windows))]
pub fn set_autostart_enabled(_enabled: bool) -> bool {
    false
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
        // Prefer portable/standalone binary (not setup installer) for in-place replacement
        let download_url = release
            .assets
            .iter()
            .find(|a| a.name.ends_with(".exe") && !a.name.to_lowercase().contains("setup"))
            .or_else(|| release.assets.iter().find(|a| a.name.ends_with(".exe")))
            .map(|a| a.browser_download_url.clone());

        Some(UpdateInfo {
            version: release.tag_name,
            html_url: release.html_url,
            download_url,
        })
    } else {
        None
    }
}

pub async fn download_and_install(download_url: &str) -> Result<(), String> {
    let current_exe =
        std::env::current_exe().map_err(|e| format!("Executable path error: {e}"))?;
    let parent = current_exe
        .parent()
        .ok_or_else(|| "Invalid executable directory".to_string())?;

    let client = reqwest::Client::builder()
        .user_agent(concat!("SummonerQueue/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub HTTP {}", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Failed reading bytes: {e}"))?;

    if bytes.len() < 100_000 || &bytes[..2] != b"MZ" {
        return Err("Downloaded file is not a valid Windows executable.".into());
    }

    let new_path = parent.join("SummonerQueue.update.exe");
    let old_path = current_exe.with_extension("exe.old");

    std::fs::write(&new_path, &bytes)
        .map_err(|e| format!("Write failed (folder read-only?): {e}"))?;

    if old_path.exists() {
        let _ = std::fs::remove_file(&old_path);
    }

    std::fs::rename(&current_exe, &old_path)
        .map_err(|e| format!("Could not swap old binary: {e}"))?;

    if let Err(e) = std::fs::rename(&new_path, &current_exe) {
        let _ = std::fs::rename(&old_path, &current_exe);
        return Err(format!("Could not activate new binary: {e}"));
    }

    std::process::Command::new(&current_exe)
        .spawn()
        .map_err(|e| format!("Restart failed: {e}"))?;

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
