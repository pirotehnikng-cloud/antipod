pub mod antidetect;
pub mod api_agent;
pub mod browser;
pub mod config;
pub mod discovery;
pub mod installer;
pub mod isolation;
pub mod job;
pub mod launcher;
pub mod mcp;
pub mod memory;
pub mod metrics;
pub mod mostlogin;
pub mod oauth;
pub mod proxy;
pub mod russian_patch;
pub mod snapshot;
pub mod store;
pub mod theme;
pub mod worktree;

use thiserror::Error;

pub use browser::{
    open_browser_for_profile, open_chrome_profile, open_chrome_profile_with_proxy,
    resolve_browser_exe, resolve_chrome_exe,
};
pub use antidetect::{
    close_antidetect_profile, list_antidetect_profiles, open_antidetect_profile,
    AntidetectLaunchInfo, AntidetectProfileInfo, AntidetectProvider,
};
pub use config::{
    app_data_dir, config_path, detect_windows_ui_language, export_config_to, import_config_from,
    load_config, mask_secret_key, remove_api_provider, remove_profile, remove_proxy_entry,
    remove_workspace_entry, save_antidetect_settings, save_assistant_settings, save_config,
    save_intercept_oauth, save_mostlogin_settings, save_tray_behavior, save_ui_language,
    set_mostlogin_cdp_port,
    update_or_rename_profile, upsert_api_provider, upsert_profile, upsert_proxy_entry,
    upsert_workspace_entry, ApiProviderEntry, AppConfig, EngineKind, LaunchMode, ProfileConfig,
    ProxyEntry, WorkspaceEntry,
};
pub use api_agent::{
    import_custom_models_providers, run_api_agent, test_api_provider, AgentStepTrace,
    ApiAgentRunRequest, ApiAgentRunResult, ApiProviderTestResult,
};
pub use installer::{
    install_tool, install_tool_with_progress, scan_installable_tools, InstallProgress,
    InstallRunResult, InstallerItemStatus,
};
pub use isolation::{
    clear_profile_cache, connect_profile_ssh, disconnect_profile_ssh, import_system_account,
    profile_ssh_status, SystemImportStats,
};
pub use mcp::{run_mcp_memory_server, sync_external_engine_mcp, sync_mcp_memory_config};
pub use memory::{
    build_handoff_bundle, claim_agent_task, complete_agent_task, copy_conversation_to_profile,
    create_agent_task, delete_agent_task, delete_memory, get_project_brief, list_agent_tasks,
    list_file_locks, list_memories, list_profile_conversations, list_team_events,
    profile_activity_stats, reindex_profile_chats, save_memory, save_project_brief,
    search_chats, search_memories, set_agent_task_stage, AgentTask, ChatSearchHit,
    ConversationSummary, FileLockInfo, HandoffBundle, IndexStats, MemoryCard,
    ProfileActivityStats, ProjectBrief, TeamEvent,
};
pub use russian_patch::{
    apply_profile_locale, apply_russian_patch, install_vscode_ru_language_pack,
    remove_russian_patch, russian_patch_status, RussianPatchStatus,
};
pub use job::focus_process_window;
pub use launcher::{
    launch_by_name, launch_by_name_with_proxy, launch_detached, launch_detached_with_proxy,
    stop_detached_by_name, unregister_runtime_state, RunningInstance,
};
pub use metrics::{measure_many, ProcessMetrics};
pub use mostlogin::{
    close_mostlogin_profile, list_mostlogin_profiles, open_mostlogin_profile, open_url_via_cdp,
    MostLoginLaunchInfo, MostLoginProfileInfo, DEFAULT_MOSTLOGIN_API_URL,
};
pub use oauth::{
    apply_external_browser_setting, copy_to_clipboard, extract_url_from_args,
    handle_intercepted_url, take_last_oauth_notice,
};
pub use proxy::{
    mask_proxy_str, test_proxy, ProxyBridge, ProxyConfig, ProxyScheme, ProxyTestResult,
};
pub use store::{
    create_custom_skill, install_store_item_to_target, list_store_catalog,
    uninstall_store_item_from_target, StoreCatalogEntry, StoreItem, StoreKind,
};
pub use snapshot::{
    create_snapshot, delete_snapshot, list_snapshots, restore_snapshot, SnapshotFileRecord,
    SnapshotInfo,
};
pub use worktree::{
    inspect_repo_worktrees, list_repo_worktrees, merge_worktree_branch, FileOverlapInfo,
    WorktreeEntryInfo, WorktreeOverlapReport,
};

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("Ошибка ввода-вывода: {0}")]
    Io(#[from] std::io::Error),
    #[error("Ошибка JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Ошибка конфигурации: {0}")]
    Config(String),
    #[error("Профиль '{0}' не найден в profiles.toml")]
    ProfileNotFound(String),
    #[error("Бинарник не найден: {0}")]
    BinaryNotFound(String),
    #[error("Ошибка изоляции: {0}")]
    Isolation(String),
    #[error("Ошибка процесса: {0}")]
    Process(String),
    #[error("Ошибка Git: {0}")]
    Git(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn default_config_roundtrip() {
        let cfg = AppConfig::default();
        let toml_str = toml::to_string_pretty(&cfg).expect("serialize");
        let parsed: AppConfig = toml::from_str(&toml_str).expect("deserialize");
        assert_eq!(parsed.profiles.len(), 2);
        assert_eq!(parsed.profiles[0].name, "personal");
        assert!(parsed.intercept_oauth);
    }

    #[test]
    fn windows_drive_splitting() {
        let (drive, rest) = isolation::split_windows_drive(Path::new(r"D:\AntiPod\work\home"));
        assert_eq!(drive, "D:");
        assert_eq!(rest, r"\AntiPod\work\home");
    }

    #[test]
    fn titlebar_color_written() {
        let dir = std::env::temp_dir().join("antipod_test_theme");
        let _ = std::fs::remove_dir_all(&dir);
        theme::apply_titlebar_color(&dir, "#1f4e3d").expect("apply color");

        let raw = std::fs::read_to_string(dir.join("User").join("settings.json")).expect("read");
        assert!(raw.contains("#1f4e3d"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn current_process_measured() {
        let pid = std::process::id();
        let res = measure_many(&[pid]);
        let m = res.get(&pid).expect("current pid metrics");
        assert!(m.alive);
        assert!(m.process_count >= 1);
    }
}
