use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use directories::BaseDirs;
use serde::{Deserialize, Serialize};

use crate::antidetect::{AntidetectProvider, DEFAULT_MOSTLOGIN_API_URL};
use crate::CoreError;

const PORTABLE_FLAG_FILE: &str = "portable.flag";
const CONFIG_FILE: &str = "profiles.toml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LaunchMode {
    #[default]
    Ide,
    App,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum EngineKind {
    #[default]
    Antigravity,
    Opencode,
    ClaudeCode,
    Cursor,
    Codex,
    CustomCli,
}

impl EngineKind {
    pub fn short_badge(self) -> &'static str {
        match self {
            Self::Antigravity => "AG",
            Self::Opencode => "OC",
            Self::ClaudeCode => "CC",
            Self::Cursor => "CR",
            Self::Codex => "CX",
            Self::CustomCli => "CLI",
        }
    }

    pub fn default_command(self) -> Option<&'static str> {
        match self {
            Self::Antigravity => None,
            Self::Opencode => Some("opencode"),
            Self::ClaudeCode => Some("claude"),
            Self::Cursor => Some("cursor"),
            Self::Codex => Some("codex"),
            Self::CustomCli => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyEntry {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiProviderEntry {
    pub id: String,
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    #[serde(default)]
    pub site_url: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceEntry {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    #[serde(default = "default_scope")]
    pub memory_scope: String,
    #[serde(default)]
    pub note: Option<String>,
}

fn default_scope() -> String {
    "global".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileConfig {
    pub name: String,
    #[serde(default)]
    pub engine: EngineKind,
    #[serde(default)]
    pub mode: LaunchMode,
    #[serde(default = "default_color")]
    pub titlebar_color: String,
    pub default_project: PathBuf,
    #[serde(default)]
    pub chrome_profile: Option<String>,
    #[serde(default)]
    pub browser_path: Option<PathBuf>,
    #[serde(default)]
    pub antidetect_provider: Option<AntidetectProvider>,
    #[serde(default, alias = "antidetect_profile_id")]
    pub mostlogin_profile_id: Option<String>,
    #[serde(default)]
    pub proxy: Option<String>,
    #[serde(default)]
    pub proxy_id: Option<String>,
    #[serde(default)]
    pub api_provider_id: Option<String>,
    #[serde(default)]
    pub custom_command: Option<String>,
    #[serde(default)]
    pub extra_env: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_profiles_root")]
    pub profiles_root: PathBuf,
    #[serde(default)]
    pub exe_path: Option<PathBuf>,
    #[serde(default)]
    pub isolate_extensions: bool,
    #[serde(default = "default_true")]
    pub share_dev_toolchains: bool,
    #[serde(default = "default_true")]
    pub auto_git_worktree: bool,
    #[serde(default = "default_true")]
    pub intercept_oauth: bool,
    #[serde(default = "default_true")]
    pub enable_mcp_memory: bool,
    #[serde(default)]
    pub enable_ru_patch: bool,
    #[serde(default)]
    pub gemini_api_key: Option<String>,
    #[serde(default)]
    pub ui_language: Option<String>,
    #[serde(default = "default_true")]
    pub minimize_to_tray: bool,
    #[serde(default)]
    pub close_to_tray: bool,
    #[serde(default)]
    pub antidetect_provider: AntidetectProvider,
    #[serde(default = "default_mostlogin_api_url")]
    pub mostlogin_api_url: String,
    #[serde(default)]
    pub mostlogin_api_token: Option<String>,
    #[serde(default)]
    pub proxy_pool: Vec<ProxyEntry>,
    #[serde(default)]
    pub api_providers: Vec<ApiProviderEntry>,
    #[serde(default)]
    pub workspaces: Vec<WorkspaceEntry>,
    #[serde(default)]
    pub profiles: Vec<ProfileConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            profiles_root: default_profiles_root(),
            exe_path: None,
            isolate_extensions: false,
            share_dev_toolchains: true,
            auto_git_worktree: true,
            intercept_oauth: true,
            enable_mcp_memory: true,
            enable_ru_patch: false,
            gemini_api_key: None,
            ui_language: None,
            minimize_to_tray: true,
            close_to_tray: false,
            antidetect_provider: AntidetectProvider::MostLogin,
            mostlogin_api_url: default_mostlogin_api_url(),
            mostlogin_api_token: None,
            proxy_pool: Vec::new(),
            api_providers: Vec::new(),
            workspaces: Vec::new(),
            profiles: vec![
                ProfileConfig {
                    name: "personal".to_string(),
                    engine: EngineKind::Antigravity,
                    mode: LaunchMode::Ide,
                    titlebar_color: "#1f4e3d".to_string(),
                    default_project: PathBuf::from(r"C:\Projects"),
                    chrome_profile: Some("Profile 1".to_string()),
                    browser_path: None,
                    antidetect_provider: None,
                    mostlogin_profile_id: None,
                    proxy: None,
                    proxy_id: None,
                    api_provider_id: None,
                    custom_command: None,
                    extra_env: None,
                    tags: Vec::new(),
                },
                ProfileConfig {
                    name: "work".to_string(),
                    engine: EngineKind::Antigravity,
                    mode: LaunchMode::Ide,
                    titlebar_color: "#2b3a55".to_string(),
                    default_project: PathBuf::from(r"C:\Projects"),
                    chrome_profile: Some("Profile 2".to_string()),
                    browser_path: None,
                    antidetect_provider: None,
                    mostlogin_profile_id: None,
                    proxy: None,
                    proxy_id: None,
                    api_provider_id: None,
                    custom_command: None,
                    extra_env: None,
                    tags: Vec::new(),
                },
            ],
        }
    }
}

fn default_color() -> String {
    "#2b3a55".to_string()
}

fn default_mostlogin_api_url() -> String {
    DEFAULT_MOSTLOGIN_API_URL.to_string()
}

fn default_profiles_root() -> PathBuf {
    if let Some(dir) = portable_dir() {
        dir.join("AntiPodProfiles")
    } else {
        PathBuf::from(r"C:\AntiPodProfiles")
    }
}

fn default_true() -> bool {
    true
}

fn is_portable_dir(dir: &Path) -> bool {
    dir.join(PORTABLE_FLAG_FILE).exists() || dir.join(CONFIG_FILE).exists()
}

pub fn portable_dir() -> Option<PathBuf> {
    let exe = env::current_exe().ok()?;
    let dir = exe.parent()?;
    if is_portable_dir(dir) {
        Some(dir.to_path_buf())
    } else {
        None
    }
}

pub fn app_data_dir() -> Result<PathBuf, CoreError> {
    if let Some(dir) = portable_dir() {
        return Ok(dir);
    }
    let dirs = BaseDirs::new()
        .ok_or_else(|| CoreError::Config("Не удалось определить каталог APPDATA".to_string()))?;
    Ok(dirs.config_dir().join("antipod"))
}

pub fn config_path() -> Result<PathBuf, CoreError> {
    Ok(app_data_dir()?.join(CONFIG_FILE))
}

pub fn state_path() -> Result<PathBuf, CoreError> {
    Ok(app_data_dir()?.join("state.json"))
}

pub fn load_config() -> Result<AppConfig, CoreError> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let raw = fs::read_to_string(&path)?;
    toml::from_str(&raw).map_err(|e| CoreError::Config(format!("Ошибка разбора TOML: {e}")))
}

pub fn save_config(cfg: &AppConfig) -> Result<PathBuf, CoreError> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let serialized = toml::to_string_pretty(cfg)
        .map_err(|e| CoreError::Config(format!("Ошибка сериализации TOML: {e}")))?;
    fs::write(&path, serialized)?;
    Ok(path)
}

pub fn save_antidetect_settings(
    provider: AntidetectProvider,
    api_url: String,
    api_token: Option<String>,
) -> Result<AppConfig, CoreError> {
    let mut cfg = load_config()?;
    let trimmed_url = api_url.trim();
    cfg.antidetect_provider = provider;
    cfg.mostlogin_api_url = if trimmed_url.is_empty() {
        provider.default_api_url().to_string()
    } else {
        trimmed_url.to_string()
    };
    cfg.mostlogin_api_token = api_token
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    save_config(&cfg)?;
    Ok(cfg)
}

pub fn save_mostlogin_settings(
    api_url: String,
    api_token: Option<String>,
) -> Result<AppConfig, CoreError> {
    let cfg = load_config()?;
    save_antidetect_settings(cfg.antidetect_provider, api_url, api_token)
}

pub fn save_intercept_oauth(enabled: bool) -> Result<AppConfig, CoreError> {
    let mut cfg = load_config()?;
    cfg.intercept_oauth = enabled;
    save_config(&cfg)?;
    Ok(cfg)
}

pub fn save_assistant_settings(
    enable_mcp_memory: bool,
    enable_ru_patch: bool,
    gemini_api_key: Option<String>,
) -> Result<AppConfig, CoreError> {
    let mut cfg = load_config()?;
    cfg.enable_mcp_memory = enable_mcp_memory;
    cfg.enable_ru_patch = enable_ru_patch;
    cfg.gemini_api_key = gemini_api_key
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    save_config(&cfg)?;
    Ok(cfg)
}

pub fn upsert_profile(profile: ProfileConfig) -> Result<AppConfig, CoreError> {
    let mut cfg = load_config()?;
    if let Some(existing) = cfg.profiles.iter_mut().find(|p| p.name == profile.name) {
        *existing = profile;
    } else {
        cfg.profiles.push(profile);
    }
    save_config(&cfg)?;
    Ok(cfg)
}

pub fn update_or_rename_profile(
    original_name: Option<&str>,
    profile: ProfileConfig,
) -> Result<AppConfig, CoreError> {
    let Some(orig) = original_name.map(str::trim).filter(|s| !s.is_empty()) else {
        return upsert_profile(profile);
    };
    if orig == profile.name {
        return upsert_profile(profile);
    }

    let mut cfg = load_config()?;
    if cfg.profiles.iter().any(|p| p.name == profile.name) {
        return Err(CoreError::Config(format!(
            "Профиль '{}' уже существует",
            profile.name
        )));
    }

    let old_dir = cfg.profiles_root.join(orig);
    let new_dir = cfg.profiles_root.join(&profile.name);
    if old_dir.exists() && !new_dir.exists() {
        let _ = fs::rename(&old_dir, &new_dir);
    }

    if let Some(existing) = cfg.profiles.iter_mut().find(|p| p.name == orig) {
        *existing = profile;
    } else {
        cfg.profiles.push(profile);
    }
    save_config(&cfg)?;
    Ok(cfg)
}

pub fn remove_profile(name: &str) -> Result<AppConfig, CoreError> {
    let mut cfg = load_config()?;
    cfg.profiles.retain(|p| p.name != name);
    save_config(&cfg)?;
    Ok(cfg)
}

impl AppConfig {
    pub fn effective_provider(&self, profile: &ProfileConfig) -> AntidetectProvider {
        profile.antidetect_provider.unwrap_or(self.antidetect_provider)
    }

    pub fn effective_api_url(&self, provider: AntidetectProvider) -> String {
        if provider == self.antidetect_provider && !self.mostlogin_api_url.trim().is_empty() {
            self.mostlogin_api_url.clone()
        } else {
            provider.default_api_url().to_string()
        }
    }

    pub fn effective_proxy(&self, profile: &ProfileConfig) -> Option<String> {
        if let Some(pid) = profile
            .proxy_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if let Some(entry) = self.proxy_pool.iter().find(|e| e.id == pid) {
                let u = entry.url.trim();
                if !u.is_empty() {
                    return Some(u.to_string());
                }
            }
        }
        profile
            .proxy
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
    }
}

pub fn upsert_proxy_entry(entry: ProxyEntry) -> Result<Vec<ProxyEntry>, CoreError> {
    let mut cfg = load_config()?;
    if let Some(existing) = cfg.proxy_pool.iter_mut().find(|p| p.id == entry.id) {
        *existing = entry;
    } else {
        cfg.proxy_pool.push(entry);
    }
    save_config(&cfg)?;
    Ok(cfg.proxy_pool)
}

pub fn remove_proxy_entry(id: &str) -> Result<Vec<ProxyEntry>, CoreError> {
    let mut cfg = load_config()?;
    cfg.proxy_pool.retain(|p| p.id != id);
    for p in &mut cfg.profiles {
        if p.proxy_id.as_deref() == Some(id) {
            p.proxy_id = None;
        }
    }
    save_config(&cfg)?;
    Ok(cfg.proxy_pool)
}

pub fn upsert_workspace_entry(entry: WorkspaceEntry) -> Result<Vec<WorkspaceEntry>, CoreError> {
    let mut cfg = load_config()?;
    if let Some(existing) = cfg.workspaces.iter_mut().find(|w| w.id == entry.id) {
        *existing = entry;
    } else {
        cfg.workspaces.push(entry);
    }
    save_config(&cfg)?;
    Ok(cfg.workspaces)
}

pub fn remove_workspace_entry(id: &str) -> Result<Vec<WorkspaceEntry>, CoreError> {
    let mut cfg = load_config()?;
    cfg.workspaces.retain(|w| w.id != id);
    save_config(&cfg)?;
    Ok(cfg.workspaces)
}

pub fn mask_secret_key(raw: &str) -> String {
    let clean = raw.trim();
    if clean.is_empty() {
        return "без ключа".to_string();
    }
    let chars: Vec<char> = clean.chars().collect();
    if chars.len() <= 8 {
        return "••••".to_string();
    }
    let head: String = chars[..4].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}…{tail}")
}

pub fn upsert_api_provider(entry: ApiProviderEntry) -> Result<Vec<ApiProviderEntry>, CoreError> {
    let mut cfg = load_config()?;
    if let Some(existing) = cfg.api_providers.iter_mut().find(|p| p.id == entry.id) {
        *existing = entry;
    } else {
        cfg.api_providers.push(entry);
    }
    save_config(&cfg)?;
    Ok(cfg.api_providers)
}

pub fn remove_api_provider(id: &str) -> Result<Vec<ApiProviderEntry>, CoreError> {
    let mut cfg = load_config()?;
    cfg.api_providers.retain(|p| p.id != id);
    for p in &mut cfg.profiles {
        if p.api_provider_id.as_deref() == Some(id) {
            p.api_provider_id = None;
        }
    }
    save_config(&cfg)?;
    Ok(cfg.api_providers)
}

pub fn save_ui_language(lang: Option<String>) -> Result<Option<String>, CoreError> {
    let mut cfg = load_config()?;
    let normalized = lang.and_then(|raw| match raw.trim().to_ascii_lowercase().as_str() {
        "ru" | "en" => Some(raw.trim().to_ascii_lowercase()),
        _ => None,
    });
    cfg.ui_language = normalized.clone();
    save_config(&cfg)?;
    Ok(normalized)
}

pub fn save_tray_behavior(minimize_to_tray: bool, close_to_tray: bool) -> Result<(), CoreError> {
    let mut cfg = load_config()?;
    cfg.minimize_to_tray = minimize_to_tray;
    cfg.close_to_tray = close_to_tray;
    save_config(&cfg)?;
    Ok(())
}

pub fn detect_windows_ui_language() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if let Ok(out) = std::process::Command::new("reg")
            .args([
                "query",
                r"HKCU\Control Panel\International",
                "/v",
                "LocaleName",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
                for line in text.lines() {
                    if line.contains("localename") {
                        return if line.contains("ru") { "ru" } else { "en" };
                    }
                }
            }
        }
    }
    if let Ok(env_lang) = env::var("LANG").or_else(|_| env::var("LC_ALL")) {
        if env_lang.to_ascii_lowercase().starts_with("ru") {
            return "ru";
        }
        return "en";
    }
    "en"
}

pub fn export_config_to(dest: &Path) -> Result<(), CoreError> {
    let cfg = load_config()?;
    let serialized = toml::to_string_pretty(&cfg)
        .map_err(|e| CoreError::Config(format!("Ошибка сериализации TOML: {e}")))?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(dest, serialized)?;
    Ok(())
}

pub fn import_config_from(src: &Path) -> Result<AppConfig, CoreError> {
    let raw = fs::read_to_string(src)?;
    let cfg: AppConfig =
        toml::from_str(&raw).map_err(|e| CoreError::Config(format!("Ошибка разбора TOML: {e}")))?;
    save_config(&cfg)?;
    Ok(cfg)
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RuntimeState {
    pub pids: HashMap<String, u32>,
    pub active_repos: HashMap<String, PathBuf>,
    #[serde(default)]
    pub last_launched_profile: Option<String>,
    #[serde(default)]
    pub mostlogin_cdp_ports: HashMap<String, u16>,
}

pub fn load_state() -> RuntimeState {
    let Ok(path) = state_path() else {
        return RuntimeState::default();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return RuntimeState::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_state(state: &RuntimeState) -> Result<(), CoreError> {
    let path = state_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let serialized = serde_json::to_string_pretty(state)?;
    fs::write(path, serialized)?;
    Ok(())
}

pub fn set_mostlogin_cdp_port(profile_name: &str, port: Option<u16>) {
    let mut state = load_state();
    match port {
        Some(p) if p > 0 => {
            state.mostlogin_cdp_ports.insert(profile_name.to_string(), p);
        }
        _ => {
            state.mostlogin_cdp_ports.remove(profile_name);
        }
    }
    let _ = save_state(&state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_portable_flag_and_config() {
        let base = env::temp_dir().join("antipod_portable_test");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("create temp dir");
        assert!(!is_portable_dir(&base));

        let flag = base.join(PORTABLE_FLAG_FILE);
        fs::write(&flag, "").expect("write flag");
        assert!(is_portable_dir(&base));

        fs::remove_file(&flag).expect("remove flag");
        fs::write(base.join(CONFIG_FILE), "").expect("write config");
        assert!(is_portable_dir(&base));

        let _ = fs::remove_dir_all(&base);
    }
}
