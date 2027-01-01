use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use antipod_core::{EngineKind, LaunchMode, ProfileConfig};
use serde::{Deserialize, Serialize};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, State, WindowEvent, Wry,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

const TRAY_ID: &str = "antipod-tray";
const PROFILE_PREFIX: &str = "profile:";
const FOCUS_PREFIX: &str = "focus:";
const RELEASES_URL: &str = "https://github.com/pirotehnikng-cloud/antipod/releases";

struct ActiveBridge {
    raw_proxy: String,
    bridge: antipod_core::ProxyBridge,
}

struct AppState {
    running: Mutex<HashMap<String, antipod_core::RunningInstance>>,
    bridges: Mutex<HashMap<String, ActiveBridge>>,
    logs: Mutex<Vec<String>>,
    minimize_to_tray: AtomicBool,
    close_to_tray: AtomicBool,
    last_tray_restore: Mutex<Option<Instant>>,
    install_progress: Arc<Mutex<antipod_core::InstallProgress>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            running: Mutex::new(HashMap::new()),
            bridges: Mutex::new(HashMap::new()),
            logs: Mutex::new(Vec::new()),
            minimize_to_tray: AtomicBool::new(true),
            close_to_tray: AtomicBool::new(false),
            last_tray_restore: Mutex::new(None),
            install_progress: Arc::new(Mutex::new(antipod_core::InstallProgress::default())),
        }
    }
}

fn hide_main_to_tray(app: &AppHandle) -> Result<(), String> {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_visible(true);
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_skip_taskbar(true);
        win.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn show_main_window(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut guard) = state.last_tray_restore.lock() {
            *guard = Some(Instant::now());
        }
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.set_skip_taskbar(false);
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn append_log(state: &AppState, msg: impl Into<String>) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() % 86_400)
        .unwrap_or(0);
    let h = secs / 3_600;
    let m = (secs % 3_600) / 60;
    let s = secs % 60;
    let entry = format!("[{h:02}:{m:02}:{s:02}] {}", msg.into());
    if let Ok(mut logs) = state.logs.lock() {
        logs.push(entry);
        if logs.len() > 120 {
            let drain_count = logs.len() - 120;
            logs.drain(..drain_count);
        }
    }
}

#[derive(Serialize)]
struct ProfileStatus {
    name: String,
    engine: EngineKind,
    mode: LaunchMode,
    pid: Option<u32>,
    ram_mb: Option<u64>,
    process_count: Option<usize>,
    titlebar_color: String,
    default_project: String,
    chrome_profile: Option<String>,
    browser_path: Option<String>,
    antidetect_provider: Option<antipod_core::AntidetectProvider>,
    mostlogin_profile_id: Option<String>,
    proxy: Option<String>,
    manual_proxy: Option<String>,
    proxy_id: Option<String>,
    proxy_display: Option<String>,
    api_provider_id: Option<String>,
    custom_command: Option<String>,
    extra_env: Option<String>,
    ssh_status: String,
    tags: Vec<String>,
    conversations_count: usize,
    last_active_at: Option<i64>,
    recent_turns_5h: usize,
}

#[derive(Serialize)]
struct MostLoginSettings {
    provider: antipod_core::AntidetectProvider,
    api_url: String,
    api_token: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveProfileInput {
    original_name: Option<String>,
    name: String,
    engine: Option<EngineKind>,
    mode: LaunchMode,
    titlebar_color: String,
    default_project: String,
    chrome_profile: Option<String>,
    browser_path: Option<String>,
    antidetect_provider: Option<antipod_core::AntidetectProvider>,
    mostlogin_profile_id: Option<String>,
    proxy: Option<String>,
    proxy_id: Option<String>,
    api_provider_id: Option<String>,
    custom_command: Option<String>,
    extra_env: Option<String>,
    tags: Option<Vec<String>>,
}

#[derive(Serialize)]
struct ProxyPoolItem {
    id: String,
    name: String,
    url: String,
    masked: String,
    note: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveProxyInput {
    id: Option<String>,
    name: String,
    url: String,
    note: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveWorkspaceInput {
    id: Option<String>,
    name: String,
    path: String,
    memory_scope: Option<String>,
    note: Option<String>,
}

fn open_url_in_browser(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(url)
            .spawn()
            .map_err(|e| format!("Не удалось открыть браузер: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = url;
        Err("Открытие браузера поддерживается только на Windows".to_string())
    }
}

fn ensure_proxy_url(
    state: &AppState,
    profile_name: &str,
    raw_proxy: Option<&str>,
) -> Result<Option<String>, String> {
    let mut bridges = state.bridges.lock().map_err(|e| e.to_string())?;
    let Some(trimmed) = raw_proxy.map(str::trim).filter(|s| !s.is_empty()) else {
        bridges.remove(profile_name);
        return Ok(None);
    };

    if let Some(local_url) = bridges
        .get(profile_name)
        .filter(|b| b.raw_proxy == trimmed)
        .map(|b| b.bridge.local_url())
    {
        return Ok(Some(local_url));
    }

    let parsed = antipod_core::ProxyConfig::parse(trimmed).map_err(|e| e.to_string())?;
    let bridge = antipod_core::ProxyBridge::start(parsed).map_err(|e| e.to_string())?;
    let local_url = bridge.local_url();
    bridges.insert(
        profile_name.to_string(),
        ActiveBridge {
            raw_proxy: trimmed.to_string(),
            bridge,
        },
    );
    Ok(Some(local_url))
}

fn collect_live_metrics(
    running: &mut HashMap<String, antipod_core::RunningInstance>,
) -> HashMap<String, (u32, u64, usize)> {
    let pids: Vec<u32> = running.values().map(|inst| inst.pid()).collect();
    let metrics = antipod_core::measure_many(&pids);

    let mut dead_names = Vec::new();
    let mut live = HashMap::new();

    for (name, inst) in running.iter() {
        let pid = inst.pid();
        match metrics.get(&pid) {
            Some(m) if m.alive => {
                live.insert(name.clone(), (pid, m.ram_mb, m.process_count));
            }
            _ => dead_names.push(name.clone()),
        }
    }

    for name in dead_names {
        running.remove(&name);
        antipod_core::unregister_runtime_state(&name);
    }

    live
}

#[derive(Serialize)]
struct UiLanguageState {
    saved: Option<String>,
    detected: String,
}

fn build_tray_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let cfg = antipod_core::load_config().unwrap_or_default();
    let en = cfg
        .ui_language
        .as_deref()
        .unwrap_or_else(|| antipod_core::detect_windows_ui_language())
        != "ru";
    let profiles_submenu = Submenu::new(app, if en { "Profiles" } else { "Профили" }, true)?;
    let profiles = cfg.profiles;

    let live_map = app
        .try_state::<AppState>()
        .and_then(|s| s.running.lock().ok().map(|mut m| collect_live_metrics(&mut m)))
        .unwrap_or_default();

    if profiles.is_empty() {
        let empty = MenuItem::with_id(
            app,
            "no_profiles",
            if en { "No profiles configured" } else { "Профили не настроены" },
            false,
            None::<&str>,
        )?;
        profiles_submenu.append(&empty)?;
    } else {
        for p in profiles {
            if let Some((_, ram_mb, _)) = live_map.get(&p.name) {
                let sub = Submenu::new(app, format!("● {} ({ram_mb} MB)", p.name), true)?;
                let focus_item = MenuItem::with_id(
                    app,
                    format!("{FOCUS_PREFIX}{}", p.name),
                    if en { "Focus window" } else { "Переключиться к окну" },
                    true,
                    None::<&str>,
                )?;
                let stop_item = MenuItem::with_id(
                    app,
                    format!("{PROFILE_PREFIX}{}", p.name),
                    if en { "Stop" } else { "Остановить" },
                    true,
                    None::<&str>,
                )?;
                sub.append(&focus_item)?;
                sub.append(&stop_item)?;
                profiles_submenu.append(&sub)?;
            } else {
                let item = MenuItem::with_id(
                    app,
                    format!("{PROFILE_PREFIX}{}", p.name),
                    if en {
                        format!("○ {} — launch", p.name)
                    } else {
                        format!("○ {} — запустить", p.name)
                    },
                    true,
                    None::<&str>,
                )?;
                profiles_submenu.append(&item)?;
            }
        }
    }

    let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart_item = CheckMenuItem::with_id(
        app,
        "autostart",
        if en { "Start with Windows" } else { "Запускать с Windows" },
        true,
        autostart_enabled,
        None::<&str>,
    )?;

    let show_item = MenuItem::with_id(
        app,
        "show",
        if en { "Open AntiPod" } else { "Открыть AntiPod" },
        true,
        None::<&str>,
    )?;
    let releases_item = MenuItem::with_id(
        app,
        "open_releases",
        if en { "GitHub Releases" } else { "Релизы на GitHub" },
        true,
        None::<&str>,
    )?;
    let stop_all_item = MenuItem::with_id(
        app,
        "stop_all",
        if en { "Stop all profiles" } else { "Остановить все профили" },
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(
        app,
        "quit",
        if en { "Quit" } else { "Выход" },
        true,
        None::<&str>,
    )?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    Menu::with_items(
        app,
        &[
            &show_item,
            &profiles_submenu,
            &sep1,
            &autostart_item,
            &releases_item,
            &stop_all_item,
            &sep2,
            &quit_item,
        ],
    )
}

fn refresh_tray(app: &AppHandle) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_tray_menu(app) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn toggle_profile_from_tray(app: &AppHandle, name: &str) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };

    let already_running = state
        .running
        .lock()
        .map(|m| m.contains_key(name))
        .unwrap_or(false);

    if already_running {
        if let Ok(mut map) = state.running.lock() {
            if let Some(inst) = map.remove(name) {
                let _ = inst.terminate();
            }
        }
        if let Ok(mut bridges) = state.bridges.lock() {
            bridges.remove(name);
        }
    } else if let Ok(cfg) = antipod_core::load_config() {
        let raw_proxy = cfg
            .profiles
            .iter()
            .find(|p| p.name == name)
            .and_then(|p| cfg.effective_proxy(p));
        let Ok(local_proxy) = ensure_proxy_url(&state, name, raw_proxy.as_deref()) else {
            return;
        };
        if let Ok(inst) =
            antipod_core::launch_by_name_with_proxy(&cfg, name, local_proxy.as_deref())
        {
            if let Ok(mut map) = state.running.lock() {
                map.insert(name.to_string(), inst);
            }
        }
    }

    refresh_tray(app);
}

fn stop_all_instances(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(mut map) = state.running.lock() {
            for (_, instance) in map.drain() {
                let _ = instance.terminate();
            }
        }
        if let Ok(mut bridges) = state.bridges.lock() {
            bridges.clear();
        }
    }
    refresh_tray(app);
}

#[tauri::command]
fn list_profiles(state: State<'_, AppState>) -> Result<Vec<ProfileStatus>, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let mut running = state.running.lock().map_err(|e| e.to_string())?;
    let live = collect_live_metrics(&mut running);

    let profiles_root = cfg.profiles_root.clone();
    Ok(cfg
        .profiles
        .iter()
        .map(|p| {
            let stats = live.get(&p.name).copied();
            let effective_proxy = cfg.effective_proxy(p);
            let proxy_display = antipod_core::mask_proxy_str(effective_proxy.as_deref());
            let act = antipod_core::profile_activity_stats(&profiles_root, &p.name);
            let ssh_status = antipod_core::profile_ssh_status(&profiles_root, &p.name);
            ProfileStatus {
                name: p.name.clone(),
                engine: p.engine,
                mode: p.mode,
                pid: stats.map(|s| s.0),
                ram_mb: stats.map(|s| s.1),
                process_count: stats.map(|s| s.2),
                titlebar_color: p.titlebar_color.clone(),
                default_project: p.default_project.to_string_lossy().to_string(),
                chrome_profile: p.chrome_profile.clone(),
                browser_path: p.browser_path.as_ref().map(|bp| bp.to_string_lossy().to_string()),
                antidetect_provider: p.antidetect_provider,
                mostlogin_profile_id: p.mostlogin_profile_id.clone(),
                proxy: effective_proxy,
                manual_proxy: p.proxy.clone(),
                proxy_id: p.proxy_id.clone(),
                proxy_display,
                api_provider_id: p.api_provider_id.clone(),
                custom_command: p.custom_command.clone(),
                extra_env: p.extra_env.clone(),
                ssh_status,
                tags: p.tags.clone(),
                conversations_count: act.conversations_count,
                last_active_at: act.last_active_at,
                recent_turns_5h: act.recent_turns_5h,
            }
        })
        .collect())
}

#[tauri::command]
fn launch_profile(name: String, app: AppHandle, state: State<'_, AppState>) -> Result<u32, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let profile = cfg
        .profiles
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| format!("Профиль '{name}' не найден"))?;
    let eff_proxy = cfg.effective_proxy(profile);
    let local_proxy = ensure_proxy_url(&state, &profile.name, eff_proxy.as_deref())?;
    let instance = antipod_core::launch_by_name_with_proxy(&cfg, &name, local_proxy.as_deref())
        .map_err(|e| e.to_string())?;
    let pid = instance.pid();

    state
        .running
        .lock()
        .map_err(|e| e.to_string())?
        .insert(name.clone(), instance);

    append_log(&state, format!("Запущен профиль \"{name}\" (PID {pid})"));
    refresh_tray(&app);
    Ok(pid)
}

#[tauri::command]
fn stop_profile(name: String, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(instance) = state.running.lock().map_err(|e| e.to_string())?.remove(&name) {
        instance.terminate().map_err(|e| e.to_string())?;
    }
    if let Ok(mut bridges) = state.bridges.lock() {
        bridges.remove(&name);
    }
    append_log(&state, format!("Остановлен профиль \"{name}\""));
    refresh_tray(&app);
    Ok(())
}

#[tauri::command]
fn focus_profile(name: String, state: State<'_, AppState>) -> Result<(), String> {
    let pid = state
        .running
        .lock()
        .map_err(|e| e.to_string())?
        .get(&name)
        .map(|inst| inst.pid())
        .ok_or_else(|| format!("Профиль '{name}' не запущен"))?;

    if antipod_core::focus_process_window(pid) {
        Ok(())
    } else {
        Err(format!("Не удалось найти активное окно для профиля '{name}'"))
    }
}

#[tauri::command]
async fn open_chrome_oauth(name: String, state: State<'_, AppState>) -> Result<u32, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let profile = cfg
        .profiles
        .iter()
        .find(|p| p.name == name)
        .cloned()
        .ok_or_else(|| format!("Профиль '{name}' не найден"))?;

    if let Some(ml_id) = profile
        .mostlogin_profile_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
    {
        let provider = cfg.effective_provider(&profile);
        let provider_name = provider.display_name();
        let api_url = cfg.effective_api_url(provider);
        let api_token = cfg.mostlogin_api_token;
        let info = tauri::async_runtime::spawn_blocking(move || {
            antipod_core::open_antidetect_profile(
                provider,
                Some(&api_url),
                api_token.as_deref(),
                &ml_id,
                None,
            )
        })
        .await
        .map_err(|e| format!("Ошибка потока {provider_name} API: {e}"))?
        .map_err(|e| e.to_string())?;

        if info.port.is_some() {
            antipod_core::set_mostlogin_cdp_port(&profile.name, info.port);
        }
        return Ok(info.pid.unwrap_or(0));
    }

    let eff_proxy = cfg.effective_proxy(&profile);
    let local_proxy = ensure_proxy_url(&state, &profile.name, eff_proxy.as_deref())?;
    let chrome_data = cfg.profiles_root.join(&profile.name).join("chrome-data");
    let isolated_dir = local_proxy.as_ref().map(|_| chrome_data.as_path());

    antipod_core::open_browser_for_profile(
        profile.browser_path.as_deref(),
        profile.chrome_profile.as_deref(),
        None,
        local_proxy.as_deref(),
        isolated_dir,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn close_mostlogin_window(name: String) -> Result<(), String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let profile = cfg
        .profiles
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| format!("Профиль '{name}' не найден"))?;
    let provider = cfg.effective_provider(profile);
    let provider_name = provider.display_name();
    let ml_id = profile
        .mostlogin_profile_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .ok_or_else(|| format!("У профиля '{name}' не указан profileId ({provider_name})"))?;

    let api_url = cfg.effective_api_url(provider);
    let api_token = cfg.mostlogin_api_token;
    tauri::async_runtime::spawn_blocking(move || {
        antipod_core::close_antidetect_profile(provider, Some(&api_url), api_token.as_deref(), &ml_id)
    })
    .await
    .map_err(|e| format!("Ошибка потока {provider_name} API: {e}"))?
    .map_err(|e| e.to_string())?;

    antipod_core::set_mostlogin_cdp_port(&name, None);
    Ok(())
}

#[tauri::command]
fn get_mostlogin_settings() -> Result<MostLoginSettings, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(MostLoginSettings {
        provider: cfg.antidetect_provider,
        api_url: cfg.mostlogin_api_url,
        api_token: cfg.mostlogin_api_token,
    })
}

#[tauri::command]
fn save_antidetect_config(
    provider: antipod_core::AntidetectProvider,
    api_url: String,
    api_token: Option<String>,
) -> Result<(), String> {
    antipod_core::save_antidetect_settings(provider, api_url, api_token)
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn save_mostlogin_config(api_url: String, api_token: Option<String>) -> Result<(), String> {
    antipod_core::save_mostlogin_settings(api_url, api_token).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn fetch_antidetect_profiles(
    provider: antipod_core::AntidetectProvider,
    api_url: String,
    api_token: Option<String>,
) -> Result<Vec<antipod_core::AntidetectProfileInfo>, String> {
    let url = api_url.trim().to_string();
    let token = api_token
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let label = provider.display_name();
    tauri::async_runtime::spawn_blocking(move || {
        antipod_core::list_antidetect_profiles(
            provider,
            (!url.is_empty()).then_some(url.as_str()),
            token.as_deref(),
        )
    })
    .await
    .map_err(|e| format!("Ошибка потока {label} API: {e}"))?
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fetch_mostlogin_profiles(
    api_url: String,
    api_token: Option<String>,
) -> Result<Vec<antipod_core::MostLoginProfileInfo>, String> {
    fetch_antidetect_profiles(antipod_core::AntidetectProvider::MostLogin, api_url, api_token).await
}

#[tauri::command]
fn get_intercept_oauth() -> Result<bool, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(cfg.intercept_oauth)
}

#[tauri::command]
fn set_intercept_oauth(enabled: bool) -> Result<(), String> {
    antipod_core::save_intercept_oauth(enabled).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn poll_oauth_notice(state: State<'_, AppState>) -> Option<String> {
    let notice = antipod_core::take_last_oauth_notice();
    if let Some(ref msg) = notice {
        append_log(&state, msg.clone());
    }
    notice
}

#[tauri::command]
fn clear_profile_cache(name: String, state: State<'_, AppState>) -> Result<u64, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let freed = antipod_core::clear_profile_cache(&cfg.profiles_root, &name)
        .map_err(|e| e.to_string())?;
    let mb = freed as f64 / (1024.0 * 1024.0);
    append_log(
        &state,
        format!("Очищен кэш профиля \"{name}\" (освобождено {mb:.1} MB)"),
    );
    Ok(freed)
}

#[tauri::command]
fn export_config(path: String, state: State<'_, AppState>) -> Result<(), String> {
    antipod_core::export_config_to(PathBuf::from(&path).as_path()).map_err(|e| e.to_string())?;
    append_log(&state, format!("Конфигурация экспортирована в {path}"));
    Ok(())
}

#[tauri::command]
fn import_config(path: String, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let cfg = antipod_core::import_config_from(PathBuf::from(&path).as_path())
        .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!(
            "Импортирована конфигурация ({} профилей) из {path}",
            cfg.profiles.len()
        ),
    );
    refresh_tray(&app);
    Ok(())
}

#[tauri::command]
async fn import_system_profile(
    name: String,
    mode: LaunchMode,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<antipod_core::SystemImportStats, String> {
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        return Err("Имя профиля не может быть пустым".to_string());
    }

    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let profiles_root = cfg.profiles_root.clone();
    let isolate_ext = cfg.isolate_extensions;
    let target_name = trimmed.clone();

    let stats = tauri::async_runtime::spawn_blocking(move || {
        antipod_core::import_system_account(&profiles_root, &target_name, isolate_ext)
    })
    .await
    .map_err(|e| format!("Ошибка потока импорта: {e}"))?
    .map_err(|e| e.to_string())?;

    if !cfg.profiles.iter().any(|p| p.name == trimmed) {
        antipod_core::upsert_profile(ProfileConfig {
            name: trimmed.clone(),
            engine: EngineKind::Antigravity,
            mode,
            titlebar_color: "#2b3a55".to_string(),
            default_project: PathBuf::from(r"C:\Projects"),
            chrome_profile: None,
            browser_path: None,
            antidetect_provider: None,
            mostlogin_profile_id: None,
            proxy: None,
            proxy_id: None,
            api_provider_id: None,
            custom_command: None,
            extra_env: None,
            tags: Vec::new(),
        })
        .map_err(|e| e.to_string())?;
    }

    let mb = stats.bytes_copied as f64 / (1024.0 * 1024.0);
    append_log(
        &state,
        format!(
            "Импортирован системный аккаунт в профиль \"{trimmed}\" ({} файлов, {mb:.1} MB)",
            stats.files_copied
        ),
    );
    refresh_tray(&app);
    Ok(stats)
}

#[tauri::command]
fn get_logs(state: State<'_, AppState>) -> Vec<String> {
    state
        .logs
        .lock()
        .map(|l| l.clone())
        .unwrap_or_default()
}

#[tauri::command]
fn clear_logs(state: State<'_, AppState>) {
    if let Ok(mut logs) = state.logs.lock() {
        logs.clear();
    }
}

#[tauri::command]
fn add_log(message: String, state: State<'_, AppState>) {
    let trimmed = message.trim();
    if !trimmed.is_empty() {
        append_log(&state, trimmed.to_string());
    }
}

#[tauri::command]
async fn test_proxy_connection(proxy: String) -> Result<antipod_core::ProxyTestResult, String> {
    let trimmed = proxy.trim().to_string();
    if trimmed.is_empty() {
        return Err("Введи адрес прокси для проверки".to_string());
    }
    let parsed = antipod_core::ProxyConfig::parse(&trimmed).map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || antipod_core::test_proxy(&parsed))
        .await
        .map_err(|e| format!("Ошибка потока проверки прокси: {e}"))?
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_profile(
    input: SaveProfileInput,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let trimmed = input.name.trim();
    if trimmed.is_empty() {
        return Err("Имя профиля не может быть пустым".to_string());
    }

    let normalized_proxy = input
        .proxy
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if let Some(ref raw) = normalized_proxy {
        antipod_core::ProxyConfig::parse(raw).map_err(|e| e.to_string())?;
    }

    let normalized_browser = input
        .browser_path
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);

    let normalized_ml_id = input
        .mostlogin_profile_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let normalized_tags: Vec<String> = input
        .tags
        .unwrap_or_default()
        .into_iter()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let normalized_proxy_id = input
        .proxy_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let normalized_custom_cmd = input
        .custom_command
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let normalized_extra_env = input
        .extra_env
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    antipod_core::update_or_rename_profile(
        input.original_name.as_deref(),
        ProfileConfig {
            name: trimmed.to_string(),
            engine: input.engine.unwrap_or(EngineKind::Antigravity),
            mode: input.mode,
            titlebar_color: input.titlebar_color,
            default_project: PathBuf::from(input.default_project),
            chrome_profile: input.chrome_profile,
            browser_path: normalized_browser,
            antidetect_provider: input.antidetect_provider,
            mostlogin_profile_id: normalized_ml_id,
            proxy: normalized_proxy.clone(),
            proxy_id: normalized_proxy_id,
            api_provider_id: input
                .api_provider_id
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            custom_command: normalized_custom_cmd,
            extra_env: normalized_extra_env,
            tags: normalized_tags,
        },
    )
    .map_err(|e| e.to_string())?;

    if let Ok(mut bridges) = state.bridges.lock() {
        bridges.remove(trimmed);
    }

    refresh_tray(&app);
    Ok(())
}

#[tauri::command]
fn delete_profile(name: String, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(inst) = state.running.lock().map_err(|e| e.to_string())?.remove(&name) {
        let _ = inst.terminate();
    }
    if let Ok(mut bridges) = state.bridges.lock() {
        bridges.remove(&name);
    }
    antipod_core::set_mostlogin_cdp_port(&name, None);
    antipod_core::remove_profile(&name).map_err(|e| e.to_string())?;
    refresh_tray(&app);
    Ok(())
}

#[derive(Serialize)]
struct AssistantSettings {
    enable_mcp_memory: bool,
    enable_ru_patch: bool,
    gemini_api_key: Option<String>,
    ru_patch_status: antipod_core::RussianPatchStatus,
}

#[tauri::command]
async fn reindex_memory_chats(state: State<'_, AppState>) -> Result<antipod_core::IndexStats, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let root = cfg.profiles_root.clone();
    let stats = tauri::async_runtime::spawn_blocking(move || antipod_core::reindex_profile_chats(&root))
        .await
        .map_err(|e| format!("Ошибка потока индексации: {e}"))?
        .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!(
            "Индекс чатов обновлён: {} профилей, {} документов",
            stats.profiles_scanned, stats.documents_indexed
        ),
    );
    Ok(stats)
}

#[tauri::command]
fn search_memory_chats(
    query: String,
    limit: Option<usize>,
) -> Result<Vec<antipod_core::ChatSearchHit>, String> {
    antipod_core::search_chats(&query, limit.unwrap_or(25)).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_memory_cards(limit: Option<usize>) -> Result<Vec<antipod_core::MemoryCard>, String> {
    antipod_core::list_memories(limit.unwrap_or(50)).map_err(|e| e.to_string())
}

#[tauri::command]
fn search_memory_cards(
    query: String,
    scope: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<antipod_core::MemoryCard>, String> {
    antipod_core::search_memories(&query, scope.as_deref(), limit.unwrap_or(30))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_memory_card(
    scope: String,
    title: String,
    content: String,
    tags: String,
    source_profile: String,
    state: State<'_, AppState>,
) -> Result<i64, String> {
    let id = antipod_core::save_memory(&scope, &title, &content, &tags, &source_profile)
        .map_err(|e| e.to_string())?;
    append_log(&state, format!("Сохранена карточка памяти #{id}: \"{title}\""));
    Ok(id)
}

#[tauri::command]
fn delete_memory_card(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    antipod_core::delete_memory(id).map_err(|e| e.to_string())?;
    append_log(&state, format!("Удалена карточка памяти #{id}"));
    Ok(())
}

#[tauri::command]
fn list_profile_handoff_conversations(
    name: String,
) -> Result<Vec<antipod_core::ConversationSummary>, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(antipod_core::list_profile_conversations(
        &cfg.profiles_root,
        &name,
    ))
}

#[tauri::command]
fn copy_profile_conversation(
    source_profile: String,
    target_profile: String,
    conversation_id: String,
) -> Result<usize, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    antipod_core::copy_conversation_to_profile(
        &cfg.profiles_root,
        &source_profile,
        &target_profile,
        &conversation_id,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn connect_profile_ssh(
    name: String,
    mode: Option<String>,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let m = mode.as_deref().unwrap_or("junction");
    let msg = antipod_core::connect_profile_ssh(&cfg.profiles_root, &name, m)
        .map_err(|e| e.to_string())?;
    append_log(&state, &msg);
    Ok(msg)
}

#[tauri::command]
fn disconnect_profile_ssh(name: String, state: State<'_, AppState>) -> Result<String, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    antipod_core::disconnect_profile_ssh(&cfg.profiles_root, &name)
        .map_err(|e| e.to_string())?;
    let msg = format!("SSH-доступ отключён от профиля \"{name}\"");
    append_log(&state, &msg);
    Ok(msg)
}

#[tauri::command]
fn quick_switch_account(
    source_profile: String,
    target_profile: String,
    conversation_id: Option<String>,
    copy_branch: bool,
    close_source: bool,
    link_ssh: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let mut actions = Vec::new();

    if copy_branch {
        if let Some(cid) = conversation_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let copied = antipod_core::copy_conversation_to_profile(
                &cfg.profiles_root,
                &source_profile,
                &target_profile,
                cid,
            )
            .map_err(|e| e.to_string())?;
            actions.push(format!("ветка скопирована ({copied} файлов)"));
        }
    }

    if link_ssh {
        antipod_core::connect_profile_ssh(&cfg.profiles_root, &target_profile, "junction")
            .map_err(|e| e.to_string())?;
        actions.push("SSH подключён".to_string());
    }

    let already_pid = state
        .running
        .lock()
        .map_err(|e| e.to_string())?
        .get(&target_profile)
        .map(|i| i.pid());

    if let Some(pid) = already_pid {
        let _ = antipod_core::focus_process_window(pid);
        actions.push(format!("фокус на \"{target_profile}\""));
    } else {
        let target_prof = cfg
            .profiles
            .iter()
            .find(|p| p.name == target_profile)
            .ok_or_else(|| format!("Профиль '{target_profile}' не найден"))?;
        let eff_proxy = cfg.effective_proxy(target_prof);
        let local_proxy = ensure_proxy_url(&state, &target_prof.name, eff_proxy.as_deref())?;
        let inst = antipod_core::launch_by_name_with_proxy(
            &cfg,
            &target_profile,
            local_proxy.as_deref(),
        )
        .map_err(|e| e.to_string())?;
        let pid = inst.pid();
        state
            .running
            .lock()
            .map_err(|e| e.to_string())?
            .insert(target_profile.clone(), inst);
        actions.push(format!("запущен \"{target_profile}\" (PID {pid})"));
    }

    if close_source && source_profile != target_profile {
        if let Some(inst) = state
            .running
            .lock()
            .map_err(|e| e.to_string())?
            .remove(&source_profile)
        {
            let _ = inst.terminate();
        }
        if let Ok(mut bridges) = state.bridges.lock() {
            bridges.remove(&source_profile);
        }
        actions.push(format!("закрыт \"{source_profile}\""));
    }

    let summary = format!("Смена аккаунта: {}", actions.join(", "));
    append_log(&state, &summary);
    refresh_tray(&app);
    Ok(summary)
}

#[tauri::command]
fn build_profile_handoff(
    name: String,
    conversation_id: Option<String>,
    format: Option<String>,
) -> Result<antipod_core::HandoffBundle, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    antipod_core::build_handoff_bundle(
        &cfg.profiles_root,
        &name,
        conversation_id.as_deref(),
        format.as_deref(),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_assistant_settings() -> Result<AssistantSettings, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let ru_patch_status = antipod_core::russian_patch_status(cfg.exe_path.as_ref());
    Ok(AssistantSettings {
        enable_mcp_memory: cfg.enable_mcp_memory,
        enable_ru_patch: cfg.enable_ru_patch,
        gemini_api_key: cfg.gemini_api_key,
        ru_patch_status,
    })
}

#[tauri::command]
async fn save_assistant_config(
    enable_mcp_memory: bool,
    enable_ru_patch: bool,
    gemini_api_key: Option<String>,
    apply_patch_now: bool,
    state: State<'_, AppState>,
) -> Result<AssistantSettings, String> {
    let cfg = antipod_core::save_assistant_settings(
        enable_mcp_memory,
        enable_ru_patch,
        gemini_api_key,
    )
    .map_err(|e| e.to_string())?;

    let ru_patch_status = if apply_patch_now {
        if enable_ru_patch {
            let st = antipod_core::apply_russian_patch(cfg.exe_path.as_ref())
                .map_err(|e| e.to_string())?;
            append_log(&state, "Применён патч русификации Antigravity IDE");
            st
        } else {
            let st = antipod_core::remove_russian_patch(cfg.exe_path.as_ref())
                .map_err(|e| e.to_string())?;
            append_log(&state, "Патч русификации Antigravity IDE откачен");
            st
        }
    } else {
        antipod_core::russian_patch_status(cfg.exe_path.as_ref())
    };

    Ok(AssistantSettings {
        enable_mcp_memory: cfg.enable_mcp_memory,
        enable_ru_patch: cfg.enable_ru_patch,
        gemini_api_key: cfg.gemini_api_key,
        ru_patch_status,
    })
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart(enabled: bool, app: AppHandle) -> Result<(), String> {
    let manager = app.autolaunch();
    if enabled {
        manager.enable().map_err(|e| e.to_string())?;
    } else {
        manager.disable().map_err(|e| e.to_string())?;
    }
    refresh_tray(&app);
    Ok(())
}

#[tauri::command]
fn export_backup(dir_path: String, state: State<'_, AppState>) -> Result<String, String> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let dest = std::path::PathBuf::from(&dir_path).join(format!("antipod-backup-{stamp}"));
    std::fs::create_dir_all(&dest).map_err(|e| format!("Не удалось создать папку бэкапа: {e}"))?;

    let mut copied = Vec::new();
    if let Ok(cfg_path) = antipod_core::config_path() {
        if cfg_path.is_file() {
            std::fs::copy(&cfg_path, dest.join("profiles.toml"))
                .map_err(|e| format!("Ошибка копирования profiles.toml: {e}"))?;
            copied.push("profiles.toml");
        }
    }
    if let Ok(mem_path) = antipod_core::memory::memory_db_path() {
        if mem_path.is_file() {
            std::fs::copy(&mem_path, dest.join("antipod_memory.db"))
                .map_err(|e| format!("Ошибка копирования antipod_memory.db: {e}"))?;
            copied.push("antipod_memory.db");
        }
    }
    let summary = format!(
        "Бэкап сохранён в {} ({})",
        dest.display(),
        if copied.is_empty() {
            "файлы не найдены".to_string()
        } else {
            copied.join(", ")
        }
    );
    append_log(&state, &summary);
    Ok(summary)
}

#[tauri::command]
fn prepare_antigravity_update(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    stop_all_instances(&app);

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let _ = std::process::Command::new("taskkill")
            .args(["/F", "/IM", "Antigravity.exe"])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
    }

    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let st = antipod_core::russian_patch_status(cfg.exe_path.as_ref());
    if st.patched {
        let _ = antipod_core::remove_russian_patch(cfg.exe_path.as_ref());
        append_log(&state, "Патч русификации откачен перед обновлением Antigravity");
    }

    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        let base = std::path::PathBuf::from(local_app).join("antigravity-updater");
        let pending = base.join("pending").join("Antigravity-x64.exe");
        let fallback = base.join("installer.exe");
        let installer = if pending.is_file() {
            Some(pending)
        } else if fallback.is_file() {
            Some(fallback)
        } else {
            None
        };
        if let Some(exe) = installer {
            std::process::Command::new(&exe)
                .spawn()
                .map_err(|e| format!("Не удалось запустить установщик {}: {e}", exe.display()))?;
            let msg = format!(
                "Процессы закрыты, патч откачен и запущен установщик {}. После установки включите патч RU снова.",
                exe.file_name().and_then(|n| n.to_str()).unwrap_or("Antigravity")
            );
            append_log(&state, &msg);
            return Ok(msg);
        }
    }

    let msg = "Все процессы Antigravity закрыты и патч RU откачен. Теперь можно запускать обновление Antigravity.".to_string();
    append_log(&state, &msg);
    Ok(msg)
}

#[derive(Serialize)]
struct TraySettingsState {
    minimize_to_tray: bool,
    close_to_tray: bool,
}

#[tauri::command]
fn hide_to_tray(app: AppHandle) -> Result<(), String> {
    hide_main_to_tray(&app)
}

#[tauri::command]
fn get_tray_settings() -> Result<TraySettingsState, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(TraySettingsState {
        minimize_to_tray: cfg.minimize_to_tray,
        close_to_tray: cfg.close_to_tray,
    })
}

#[tauri::command]
fn set_tray_settings(
    minimize_to_tray: bool,
    close_to_tray: bool,
    state: State<'_, AppState>,
) -> Result<TraySettingsState, String> {
    antipod_core::save_tray_behavior(minimize_to_tray, close_to_tray).map_err(|e| e.to_string())?;
    state
        .minimize_to_tray
        .store(minimize_to_tray, Ordering::SeqCst);
    state.close_to_tray.store(close_to_tray, Ordering::SeqCst);
    Ok(TraySettingsState {
        minimize_to_tray,
        close_to_tray,
    })
}

#[tauri::command]
async fn self_update_antipod(download_url: String, app: AppHandle) -> Result<(), String> {
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (download_url, app);
        return Err("Самообновление поддерживается только на Windows".to_string());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;

        let trimmed = download_url.trim();
        if !trimmed.starts_with("https://github.com/pirotehnikng-cloud/antipod/")
            && !trimmed.starts_with("https://objects.githubusercontent.com/")
        {
            return Err("Неразрешённый URL для обновления".to_string());
        }

        let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let pid = std::process::id();
        let temp_dir = std::env::temp_dir().join(format!("antipod_self_update_{pid}"));
        let _ = std::fs::create_dir_all(&temp_dir);
        let zip_path = temp_dir.join("antipod-update.zip");
        let stage_dir = temp_dir.join("stage");
        let script_path = temp_dir.join("apply_update.ps1");

        let ps_escape = |s: &str| s.replace('\'', "''");
        let script = format!(
            "$ErrorActionPreference = 'Stop'\n\
             Invoke-WebRequest -Uri '{}' -OutFile '{}' -UseBasicParsing\n\
             Expand-Archive -Path '{}' -DestinationPath '{}' -Force\n\
             $newExe = Get-ChildItem -Path '{}' -Filter 'AntiPod*.exe' -Recurse | Select-Object -First 1\n\
             if (-not $newExe) {{ throw 'AntiPod.exe not found in archive' }}\n\
             while (Get-Process -Id {} -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 300 }}\n\
             Start-Sleep -Milliseconds 400\n\
             Copy-Item -Path $newExe.FullName -Destination '{}' -Force\n\
             Start-Process -FilePath '{}'\n",
            ps_escape(trimmed),
            ps_escape(&zip_path.to_string_lossy()),
            ps_escape(&zip_path.to_string_lossy()),
            ps_escape(&stage_dir.to_string_lossy()),
            ps_escape(&stage_dir.to_string_lossy()),
            pid,
            ps_escape(&current_exe.to_string_lossy()),
            ps_escape(&current_exe.to_string_lossy()),
        );
        std::fs::write(&script_path, script)
            .map_err(|e| format!("Не удалось записать скрипт обновления: {e}"))?;

        stop_all_instances(&app);

        std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                &script_path.to_string_lossy(),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Не удалось запустить обновление: {e}"))?;

        app.exit(0);
        Ok(())
    }
}

#[tauri::command]
fn list_proxy_pool() -> Result<Vec<ProxyPoolItem>, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(cfg
        .proxy_pool
        .into_iter()
        .map(|p| ProxyPoolItem {
            masked: antipod_core::mask_proxy_str(Some(&p.url)).unwrap_or_else(|| p.url.clone()),
            id: p.id,
            name: p.name,
            url: p.url,
            note: p.note,
        })
        .collect())
}

#[tauri::command]
fn save_proxy_pool_entry(
    input: SaveProxyInput,
    state: State<'_, AppState>,
) -> Result<Vec<ProxyPoolItem>, String> {
    let name = input.name.trim().to_string();
    let url = input.url.trim().to_string();
    if name.is_empty() || url.is_empty() {
        return Err("Название и адрес прокси обязательны".to_string());
    }
    antipod_core::ProxyConfig::parse(&url).map_err(|e| e.to_string())?;
    let id = input
        .id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            format!("px-{ts}")
        });
    let note = input
        .note
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    antipod_core::upsert_proxy_entry(antipod_core::ProxyEntry {
        id,
        name: name.clone(),
        url,
        note,
    })
    .map_err(|e| e.to_string())?;
    if let Ok(mut bridges) = state.bridges.lock() {
        bridges.clear();
    }
    append_log(&state, format!("Сохранён прокси в пул: \"{name}\""));
    list_proxy_pool()
}

#[tauri::command]
fn delete_proxy_pool_entry(
    id: String,
    state: State<'_, AppState>,
) -> Result<Vec<ProxyPoolItem>, String> {
    antipod_core::remove_proxy_entry(&id).map_err(|e| e.to_string())?;
    if let Ok(mut bridges) = state.bridges.lock() {
        bridges.clear();
    }
    append_log(&state, format!("Удалён прокси из пула ({id})"));
    list_proxy_pool()
}

#[tauri::command]
fn list_workspaces() -> Result<Vec<antipod_core::WorkspaceEntry>, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(cfg.workspaces)
}

#[tauri::command]
fn save_workspace(
    input: SaveWorkspaceInput,
    state: State<'_, AppState>,
) -> Result<Vec<antipod_core::WorkspaceEntry>, String> {
    let name = input.name.trim().to_string();
    let path = input.path.trim().to_string();
    if name.is_empty() || path.is_empty() {
        return Err("Название проекта и путь к папке обязательны".to_string());
    }
    let id = input
        .id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            format!("ws-{ts}")
        });
    let memory_scope = input
        .memory_scope
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| name.to_lowercase());
    let note = input
        .note
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let list = antipod_core::upsert_workspace_entry(antipod_core::WorkspaceEntry {
        id,
        name: name.clone(),
        path: PathBuf::from(path),
        memory_scope,
        note,
    })
    .map_err(|e| e.to_string())?;
    append_log(&state, format!("Сохранён проект \"{name}\""));
    Ok(list)
}

#[tauri::command]
fn delete_workspace(
    id: String,
    state: State<'_, AppState>,
) -> Result<Vec<antipod_core::WorkspaceEntry>, String> {
    let list = antipod_core::remove_workspace_entry(&id).map_err(|e| e.to_string())?;
    append_log(&state, format!("Удалён проект из списка ({id})"));
    Ok(list)
}

#[tauri::command]
fn list_store_items() -> Result<Vec<antipod_core::StoreCatalogEntry>, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(antipod_core::list_store_catalog(&cfg))
}

#[tauri::command]
fn install_store_item(
    item_id: String,
    target: String,
    env_values: Option<std::collections::HashMap<String, String>>,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let envs = env_values.unwrap_or_default();
    let count = antipod_core::install_store_item_to_target(&cfg, &item_id, &target, &envs)
        .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!("AntiPod Store: установлено \"{item_id}\" -> {target} (затронуто: {count})"),
    );
    Ok(count)
}

#[tauri::command]
fn uninstall_store_item(
    item_id: String,
    target: String,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let count = antipod_core::uninstall_store_item_from_target(&cfg, &item_id, &target)
        .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!("AntiPod Store: удалено \"{item_id}\" из {target} (затронуто: {count})"),
    );
    Ok(count)
}

#[tauri::command]
fn save_custom_skill(
    name: String,
    summary: String,
    markdown: String,
    permissions: Vec<String>,
    state: State<'_, AppState>,
) -> Result<antipod_core::StoreItem, String> {
    let item = antipod_core::create_custom_skill(&name, &summary, &markdown, permissions)
        .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!("AntiPod Store: сохранён пользовательский скилл \"{}\"", item.name),
    );
    Ok(item)
}

#[tauri::command]
fn list_agent_tasks(
    scope: Option<String>,
    status: Option<String>,
) -> Result<Vec<antipod_core::AgentTask>, String> {
    antipod_core::list_agent_tasks(scope.as_deref(), status.as_deref(), 100)
        .map_err(|e| e.to_string())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
fn create_agent_task(
    scope: String,
    title: String,
    description: String,
    branch_name: String,
    role_tag: Option<String>,
    claimed_files: Option<String>,
    pipeline_next: Option<String>,
    state: State<'_, AppState>,
) -> Result<antipod_core::AgentTask, String> {
    let task = antipod_core::create_agent_task(
        &scope,
        &title,
        &description,
        &branch_name,
        role_tag.as_deref(),
        claimed_files.as_deref(),
        pipeline_next.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!("Команда: создана задача #{} \"{}\"", task.id, task.title),
    );
    Ok(task)
}

#[tauri::command]
fn claim_agent_task(
    id: i64,
    assignee: String,
    branch_name: Option<String>,
    claimed_files: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    antipod_core::claim_agent_task(
        id,
        &assignee,
        branch_name.as_deref(),
        claimed_files.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!("Команда: задача #{id} взята профилем \"{assignee}\""),
    );
    Ok(())
}

#[tauri::command]
fn move_agent_task_stage(
    id: i64,
    status: String,
    note: Option<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    antipod_core::set_agent_task_stage(id, &status, note.as_deref()).map_err(|e| e.to_string())?;
    append_log(&state, format!("Команда: задача #{id} -> {status}"));
    Ok(())
}

#[tauri::command]
fn list_team_events(limit: Option<usize>) -> Result<Vec<antipod_core::TeamEvent>, String> {
    antipod_core::list_team_events(limit.unwrap_or(30)).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_file_locks(scope: Option<String>) -> Result<Vec<antipod_core::FileLockInfo>, String> {
    antipod_core::list_file_locks(scope.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_project_brief(scope: String) -> Result<Option<antipod_core::ProjectBrief>, String> {
    antipod_core::get_project_brief(&scope).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_project_brief(
    scope: String,
    goal: String,
    rules: String,
    state: State<'_, AppState>,
) -> Result<antipod_core::ProjectBrief, String> {
    let b = antipod_core::save_project_brief(&scope, &goal, &rules).map_err(|e| e.to_string())?;
    append_log(&state, format!("Команда: обновлён брифинг [{scope}]"));
    Ok(b)
}

#[tauri::command]
fn inspect_project_worktrees(
    repo_path: String,
) -> Result<antipod_core::WorktreeOverlapReport, String> {
    antipod_core::inspect_repo_worktrees(Path::new(repo_path.trim())).map_err(|e| e.to_string())
}

#[tauri::command]
fn complete_agent_task(
    id: i64,
    assignee: Option<String>,
    result_summary: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    antipod_core::complete_agent_task(id, assignee.as_deref(), &result_summary)
        .map_err(|e| e.to_string())?;
    append_log(&state, format!("Команда: задача #{id} отмечена выполненной"));
    Ok(())
}

#[tauri::command]
fn delete_agent_task(id: i64, state: State<'_, AppState>) -> Result<(), String> {
    antipod_core::delete_agent_task(id).map_err(|e| e.to_string())?;
    append_log(&state, format!("Команда: задача #{id} удалена"));
    Ok(())
}

#[tauri::command]
fn list_project_worktrees(repo_path: String) -> Result<Vec<antipod_core::WorktreeEntryInfo>, String> {
    antipod_core::list_repo_worktrees(Path::new(repo_path.trim())).map_err(|e| e.to_string())
}

#[tauri::command]
fn merge_project_worktree(
    repo_path: String,
    branch: String,
    worktree_path: Option<String>,
    remove_worktree: bool,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let wt_buf = worktree_path
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let msg = antipod_core::merge_worktree_branch(
        Path::new(repo_path.trim()),
        &branch,
        remove_worktree,
        wt_buf.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    append_log(&state, format!("Git Merge ({branch}): {msg}"));
    Ok(msg)
}

#[tauri::command]
fn list_config_snapshots() -> Result<Vec<antipod_core::SnapshotInfo>, String> {
    antipod_core::list_snapshots().map_err(|e| e.to_string())
}

#[tauri::command]
fn create_config_snapshot(
    reason: String,
    scope: String,
    state: State<'_, AppState>,
) -> Result<antipod_core::SnapshotInfo, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let info = antipod_core::create_snapshot(&cfg, &reason, &scope).map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!("Snapshot: создан снимок {} ({} файлов)", info.id, info.files_count),
    );
    Ok(info)
}

#[tauri::command]
fn restore_config_snapshot(id: String, state: State<'_, AppState>) -> Result<usize, String> {
    let restored = antipod_core::restore_snapshot(&id).map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!("Snapshot: выполнен откат {id} (восстановлено файлов: {restored})"),
    );
    Ok(restored)
}

#[tauri::command]
fn delete_config_snapshot(id: String, state: State<'_, AppState>) -> Result<(), String> {
    antipod_core::delete_snapshot(&id).map_err(|e| e.to_string())?;
    append_log(&state, format!("Snapshot: удалён снимок {id}"));
    Ok(())
}

#[tauri::command]
fn get_ui_language() -> Result<UiLanguageState, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(UiLanguageState {
        saved: cfg.ui_language,
        detected: antipod_core::detect_windows_ui_language().to_string(),
    })
}

#[tauri::command]
fn set_ui_language(lang: String, app: AppHandle) -> Result<String, String> {
    let saved = antipod_core::save_ui_language(Some(lang.clone()))
        .map_err(|e| e.to_string())?
        .unwrap_or_else(|| "en".to_string());
    refresh_tray(&app);
    Ok(saved)
}

#[derive(Serialize)]
struct ApiProviderItem {
    id: String,
    name: String,
    base_url: String,
    api_key: String,
    masked_key: String,
    model: String,
    site_url: Option<String>,
    note: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveApiProviderInput {
    id: Option<String>,
    name: String,
    base_url: String,
    api_key: String,
    model: String,
    site_url: Option<String>,
    note: Option<String>,
}

#[tauri::command]
fn list_api_providers() -> Result<Vec<ApiProviderItem>, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(cfg
        .api_providers
        .into_iter()
        .map(|p| ApiProviderItem {
            masked_key: antipod_core::mask_secret_key(&p.api_key),
            id: p.id,
            name: p.name,
            base_url: p.base_url,
            api_key: p.api_key,
            model: p.model,
            site_url: p.site_url,
            note: p.note,
        })
        .collect())
}

#[tauri::command]
fn save_api_provider(
    input: SaveApiProviderInput,
    state: State<'_, AppState>,
) -> Result<Vec<ApiProviderItem>, String> {
    let name = input.name.trim().to_string();
    let base_url = input.base_url.trim().to_string();
    let model = input.model.trim().to_string();
    if name.is_empty() || base_url.is_empty() || model.is_empty() {
        return Err("Название, Base URL и Model ID обязательны".to_string());
    }
    let id = input
        .id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let ts = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis())
                .unwrap_or(0);
            format!("api-{ts}")
        });
    let site_url = input
        .site_url
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let note = input
        .note
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    antipod_core::upsert_api_provider(antipod_core::ApiProviderEntry {
        id,
        name: name.clone(),
        base_url,
        api_key: input.api_key.trim().to_string(),
        model,
        site_url,
        note,
    })
    .map_err(|e| e.to_string())?;
    append_log(&state, format!("API Агент: сохранён провайдер \"{name}\""));
    list_api_providers()
}

#[tauri::command]
fn delete_api_provider(
    id: String,
    state: State<'_, AppState>,
) -> Result<Vec<ApiProviderItem>, String> {
    antipod_core::remove_api_provider(id.trim()).map_err(|e| e.to_string())?;
    append_log(&state, format!("API Агент: удалён провайдер {id}"));
    list_api_providers()
}

#[tauri::command]
fn import_custom_models(state: State<'_, AppState>) -> Result<usize, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let count = antipod_core::import_custom_models_providers(&cfg).map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!("API Агент: импортировано провайдеров из Custom Models: {count}"),
    );
    Ok(count)
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err("Разрешены только URL начинающиеся с http:// или https://".to_string());
    }
    open_url_in_browser(trimmed)
}

fn resolve_agent_proxy_url(
    state: &AppState,
    cfg: &antipod_core::AppConfig,
    proxy_id: Option<&str>,
) -> Result<Option<String>, String> {
    let Some(pid) = proxy_id.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let entry = cfg
        .proxy_pool
        .iter()
        .find(|p| p.id == pid)
        .ok_or_else(|| format!("Прокси '{pid}' не найден в пуле"))?;
    let bridge_key = format!("__api_agent_{pid}");
    ensure_proxy_url(state, &bridge_key, Some(&entry.url))
}

#[tauri::command]
async fn test_api_provider(
    provider_id: String,
    proxy_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<antipod_core::ApiProviderTestResult, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let provider = cfg
        .api_providers
        .iter()
        .find(|p| p.id == provider_id.trim())
        .cloned()
        .ok_or_else(|| format!("API провайдер '{provider_id}' не найден"))?;
    let local_proxy = resolve_agent_proxy_url(&state, &cfg, proxy_id.as_deref())?;
    let name = provider.name.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        antipod_core::test_api_provider(&provider, local_proxy.as_deref())
    })
    .await
    .map_err(|e| format!("Ошибка потока теста API: {e}"))?
    .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!("API Агент: тест \"{name}\" OK ({} мс)", res.latency_ms),
    );
    Ok(res)
}

#[tauri::command]
async fn run_api_agent_task(
    provider_id: String,
    workspace_path: String,
    prompt: String,
    scope: Option<String>,
    proxy_id: Option<String>,
    task_id: Option<i64>,
    assignee_name: Option<String>,
    allow_write: bool,
    allow_shell: bool,
    max_steps: Option<usize>,
    state: State<'_, AppState>,
) -> Result<antipod_core::ApiAgentRunResult, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let local_proxy = resolve_agent_proxy_url(&state, &cfg, proxy_id.as_deref())?;
    let req = antipod_core::ApiAgentRunRequest {
        provider_id,
        workspace_path,
        prompt,
        scope,
        proxy_url: local_proxy,
        task_id,
        assignee_name,
        allow_write,
        allow_shell,
        max_steps,
    };
    let res = tauri::async_runtime::spawn_blocking(move || {
        antipod_core::run_api_agent(&cfg, &req)
    })
    .await
    .map_err(|e| format!("Ошибка потока API Агента: {e}"))?
    .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!(
            "API Агент ({} / {}): завершено за {} шагов ({} мс)",
            res.provider_name, res.model, res.steps_taken, res.latency_ms
        ),
    );
    Ok(res)
}

#[tauri::command]
fn list_installer_items() -> Result<Vec<antipod_core::InstallerItemStatus>, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    Ok(antipod_core::scan_installable_tools(&cfg))
}

#[tauri::command]
fn get_installer_progress(state: State<'_, AppState>) -> antipod_core::InstallProgress {
    state
        .install_progress
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

#[tauri::command]
async fn install_environment_tool(
    id: String,
    proxy_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<antipod_core::InstallRunResult, String> {
    let cfg = antipod_core::load_config().map_err(|e| e.to_string())?;
    let local_proxy = resolve_agent_proxy_url(&state, &cfg, proxy_id.as_deref())?;
    let progress_arc = Arc::clone(&state.install_progress);
    let res = tauri::async_runtime::spawn_blocking(move || {
        antipod_core::install_tool_with_progress(
            &cfg,
            &id,
            local_proxy.as_deref(),
            Some(&progress_arc),
        )
    })
    .await
    .map_err(|e| format!("Ошибка потока установщика: {e}"))?
    .map_err(|e| e.to_string())?;
    append_log(
        &state,
        format!(
            "Установщик ({}): {} (exit {})",
            res.name,
            if res.ok { "OK" } else { "ошибка" },
            res.exit_code
        ),
    );
    Ok(res)
}

#[tauri::command]
fn open_releases() -> Result<(), String> {
    open_url_in_browser(RELEASES_URL)
}

pub fn run() {
    if std::env::args().any(|arg| arg == "--mcp-memory") {
        let _ = antipod_core::run_mcp_memory_server();
        return;
    }

    if let Some(url) = antipod_core::extract_url_from_args(std::env::args()) {
        let _ = antipod_core::handle_intercepted_url(&url);
        return;
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .manage(AppState::default())
        .setup(|app| {
            let cfg = antipod_core::load_config().unwrap_or_default();
            if let Some(state) = app.try_state::<AppState>() {
                state
                    .minimize_to_tray
                    .store(cfg.minimize_to_tray, Ordering::SeqCst);
                state.close_to_tray.store(cfg.close_to_tray, Ordering::SeqCst);
            }

            let start_minimized = std::env::args().any(|arg| arg == "--minimized");
            if let Some(win) = app.get_webview_window("main") {
                if start_minimized {
                    let _ = win.set_skip_taskbar(true);
                    let _ = win.hide();
                } else {
                    let _ = win.set_skip_taskbar(false);
                    let _ = win.show();
                }
            }

            let menu = build_tray_menu(app.handle())?;

            let mut tray_builder = TrayIconBuilder::with_id(TRAY_ID)
                .tooltip("AntiPod — Antigravity Launcher")
                .menu(&menu)
                .show_menu_on_left_click(false);

            let tray_icon = app.default_window_icon().cloned().or_else(|| {
                tauri::image::Image::from_bytes(include_bytes!("../../../../assets/icon.png")).ok()
            });

            if let Some(icon) = tray_icon {
                tray_builder = tray_builder.icon(icon);
            }

            let tray = tray_builder
                .on_menu_event(|app, event| {
                    let id = event.id.as_ref();
                    if let Some(profile_name) = id.strip_prefix(FOCUS_PREFIX) {
                        if let Some(state) = app.try_state::<AppState>() {
                            if let Ok(map) = state.running.lock() {
                                if let Some(inst) = map.get(profile_name) {
                                    let _ = antipod_core::focus_process_window(inst.pid());
                                }
                            }
                        }
                        return;
                    }
                    if let Some(profile_name) = id.strip_prefix(PROFILE_PREFIX) {
                        toggle_profile_from_tray(app, profile_name);
                        return;
                    }
                    match id {
                        "show" => {
                            show_main_window(app);
                        }
                        "autostart" => {
                            let manager = app.autolaunch();
                            let currently = manager.is_enabled().unwrap_or(false);
                            let _ = if currently {
                                manager.disable()
                            } else {
                                manager.enable()
                            };
                            refresh_tray(app);
                        }
                        "open_releases" => {
                            let _ = open_url_in_browser(RELEASES_URL);
                        }
                        "stop_all" => stop_all_instances(app),
                        "quit" => {
                            if let Some(tray) = app.tray_by_id(TRAY_ID) {
                                let _ = tray.set_visible(false);
                            }
                            stop_all_instances(app);
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| match event {
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                    | TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } => {
                        show_main_window(tray.app_handle());
                    }
                    _ => {}
                })
                .build(app)?;

            let _ = tray.set_visible(true);
            app.manage(tray);

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                WindowEvent::Resized(size) => {
                    let app = window.app_handle();
                    let Some(state) = app.try_state::<AppState>() else {
                        return;
                    };
                    if !state.minimize_to_tray.load(Ordering::SeqCst) {
                        return;
                    }
                    let recently_restored = state
                        .last_tray_restore
                        .lock()
                        .ok()
                        .and_then(|g| *g)
                        .is_some_and(|t| t.elapsed() < Duration::from_millis(450));
                    if recently_restored {
                        return;
                    }
                    let is_min = (size.width == 0 && size.height == 0)
                        || window.is_minimized().unwrap_or(false);
                    if is_min && window.is_visible().unwrap_or(true) {
                        let _ = hide_main_to_tray(app);
                    }
                }
                WindowEvent::CloseRequested { api, .. } => {
                    let app = window.app_handle();
                    let close_to_tray = app
                        .try_state::<AppState>()
                        .map(|s| s.close_to_tray.load(Ordering::SeqCst))
                        .unwrap_or(false);
                    if close_to_tray {
                        api.prevent_close();
                        let _ = hide_main_to_tray(app);
                    } else {
                        if let Some(tray) = app.tray_by_id(TRAY_ID) {
                            let _ = tray.set_visible(false);
                        }
                        app.exit(0);
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            list_profiles,
            launch_profile,
            stop_profile,
            focus_profile,
            open_chrome_oauth,
            close_mostlogin_window,
            get_mostlogin_settings,
            save_antidetect_config,
            save_mostlogin_config,
            fetch_antidetect_profiles,
            fetch_mostlogin_profiles,
            get_intercept_oauth,
            set_intercept_oauth,
            poll_oauth_notice,
            clear_profile_cache,
            export_config,
            import_config,
            export_backup,
            prepare_antigravity_update,
            import_system_profile,
            get_logs,
            clear_logs,
            add_log,
            test_proxy_connection,
            save_profile,
            delete_profile,
            list_proxy_pool,
            save_proxy_pool_entry,
            delete_proxy_pool_entry,
            list_api_providers,
            save_api_provider,
            delete_api_provider,
            import_custom_models,
            open_external_url,
            test_api_provider,
            run_api_agent_task,
            list_workspaces,
            save_workspace,
            delete_workspace,
            list_store_items,
            install_store_item,
            uninstall_store_item,
            save_custom_skill,
            list_installer_items,
            get_installer_progress,
            install_environment_tool,
            list_agent_tasks,
            create_agent_task,
            claim_agent_task,
            move_agent_task_stage,
            complete_agent_task,
            delete_agent_task,
            list_team_events,
            list_file_locks,
            get_project_brief,
            save_project_brief,
            list_project_worktrees,
            inspect_project_worktrees,
            merge_project_worktree,
            list_config_snapshots,
            create_config_snapshot,
            restore_config_snapshot,
            delete_config_snapshot,
            get_autostart,
            set_autostart,
            get_ui_language,
            set_ui_language,
            hide_to_tray,
            get_tray_settings,
            set_tray_settings,
            self_update_antipod,
            open_releases,
            reindex_memory_chats,
            search_memory_chats,
            list_memory_cards,
            search_memory_cards,
            save_memory_card,
            delete_memory_card,
            list_profile_handoff_conversations,
            copy_profile_conversation,
            connect_profile_ssh,
            disconnect_profile_ssh,
            quick_switch_account,
            build_profile_handoff,
            get_assistant_settings,
            save_assistant_config
        ])
        .run(tauri::generate_context!())
        .expect("Ошибка запуска AntiPod GUI");
}
