use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::config::{app_data_dir, config_path, AppConfig, EngineKind};
use crate::CoreError;

const MAX_SNAPSHOTS: usize = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotFileRecord {
    pub relative_path: String,
    pub target_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotInfo {
    pub id: String,
    pub reason: String,
    pub scope: String,
    pub created_at: i64,
    pub files_count: usize,
    #[serde(default)]
    pub files: Vec<SnapshotFileRecord>,
}

fn snapshots_dir() -> Result<PathBuf, CoreError> {
    Ok(app_data_dir()?.join("snapshots"))
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn collect_config_targets(cfg: &AppConfig, cfg_file: &Path, custom_skills: &Path) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    if cfg_file.is_file() {
        out.push(("profiles.toml".to_string(), cfg_file.to_path_buf()));
    }
    if custom_skills.is_file() {
        out.push((
            "store_custom_skills.json".to_string(),
            custom_skills.to_path_buf(),
        ));
    }

    for p in &cfg.profiles {
        let home = cfg.profiles_root.join(&p.name).join("home");
        let candidates: Vec<(&str, PathBuf)> = match p.engine {
            EngineKind::Antigravity | EngineKind::CustomCli => vec![
                (
                    "gemini_antigravity_mcp.json",
                    home.join(".gemini").join("antigravity").join("mcp_config.json"),
                ),
                (
                    "gemini_config_mcp.json",
                    home.join(".gemini").join("config").join("mcp_config.json"),
                ),
            ],
            EngineKind::ClaudeCode => vec![("claude.json", home.join(".claude.json"))],
            EngineKind::Cursor => vec![("cursor_mcp.json", home.join(".cursor").join("mcp.json"))],
            EngineKind::Opencode => vec![(
                "opencode.json",
                home.join(".config").join("opencode").join("opencode.json"),
            )],
            EngineKind::Codex => vec![("codex_config.toml", home.join(".codex").join("config.toml"))],
        };
        for (label, path) in candidates {
            if path.is_file() {
                out.push((format!("profiles/{}/{}", p.name, label), path));
            }
        }
    }
    out
}

pub fn create_snapshot(cfg: &AppConfig, reason: &str, scope: &str) -> Result<SnapshotInfo, CoreError> {
    let snap_root = snapshots_dir()?;
    let cfg_file = config_path()?;
    let custom_skills = app_data_dir()?.join("store_custom_skills.json");
    create_snapshot_at(cfg, reason, scope, &snap_root, &cfg_file, &custom_skills)
}

pub fn create_snapshot_at(
    cfg: &AppConfig,
    reason: &str,
    scope: &str,
    snap_root: &Path,
    cfg_file: &Path,
    custom_skills: &Path,
) -> Result<SnapshotInfo, CoreError> {
    fs::create_dir_all(snap_root)?;
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let id = format!("snap-{millis}");
    let dir = snap_root.join(&id);
    fs::create_dir_all(&dir)?;

    let sources = collect_config_targets(cfg, cfg_file, custom_skills);
    let mut records = Vec::new();
    for (rel, src_path) in sources {
        let dest = dir.join("files").join(&rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        if fs::copy(&src_path, &dest).is_ok() {
            records.push(SnapshotFileRecord {
                relative_path: rel,
                target_path: src_path.to_string_lossy().to_string(),
            });
        }
    }

    let info = SnapshotInfo {
        id: id.clone(),
        reason: if reason.trim().is_empty() {
            "Ручной снимок конфигов".to_string()
        } else {
            reason.trim().to_string()
        },
        scope: if scope.trim().is_empty() {
            "global".to_string()
        } else {
            scope.trim().to_string()
        },
        created_at: now_unix(),
        files_count: records.len(),
        files: records,
    };

    fs::write(dir.join("meta.json"), serde_json::to_string_pretty(&info)?)?;
    prune_old_snapshots(snap_root);
    Ok(info)
}

fn prune_old_snapshots(snap_root: &Path) {
    if let Ok(mut list) = list_snapshots_at(snap_root) {
        if list.len() > MAX_SNAPSHOTS {
            for old in list.drain(MAX_SNAPSHOTS..) {
                let _ = fs::remove_dir_all(snap_root.join(&old.id));
            }
        }
    }
}

pub fn list_snapshots() -> Result<Vec<SnapshotInfo>, CoreError> {
    let snap_root = snapshots_dir()?;
    list_snapshots_at(&snap_root)
}

pub fn list_snapshots_at(snap_root: &Path) -> Result<Vec<SnapshotInfo>, CoreError> {
    if !snap_root.is_dir() {
        return Ok(Vec::new());
    }
    let mut list = Vec::new();
    for entry in fs::read_dir(snap_root)?.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let meta = p.join("meta.json");
        let Ok(raw) = fs::read_to_string(&meta) else {
            continue;
        };
        if let Ok(info) = serde_json::from_str::<SnapshotInfo>(&raw) {
            list.push(info);
        }
    }
    list.sort_by(|a, b| b.created_at.cmp(&a.created_at).then_with(|| b.id.cmp(&a.id)));
    Ok(list)
}

pub fn restore_snapshot(id: &str) -> Result<usize, CoreError> {
    let snap_root = snapshots_dir()?;
    restore_snapshot_at(id, &snap_root)
}

pub fn restore_snapshot_at(id: &str, snap_root: &Path) -> Result<usize, CoreError> {
    let clean_id = id.trim();
    if clean_id.is_empty() || clean_id.contains("..") || clean_id.contains('/') || clean_id.contains('\\') {
        return Err(CoreError::Config("Некорректный ID снимка".to_string()));
    }
    let dir = snap_root.join(clean_id);
    let raw = fs::read_to_string(dir.join("meta.json"))
        .map_err(|_| CoreError::Config(format!("Снимок '{clean_id}' не найден")))?;
    let info: SnapshotInfo = serde_json::from_str(&raw)?;

    let mut restored = 0usize;
    for rec in info.files {
        let src = dir.join("files").join(&rec.relative_path);
        if !src.is_file() {
            continue;
        }
        let dst = PathBuf::from(&rec.target_path);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&src, &dst)?;
        restored += 1;
    }
    Ok(restored)
}

pub fn delete_snapshot(id: &str) -> Result<(), CoreError> {
    let snap_root = snapshots_dir()?;
    let clean_id = id.trim();
    if clean_id.is_empty() || clean_id.contains("..") || clean_id.contains('/') || clean_id.contains('\\') {
        return Err(CoreError::Config("Некорректный ID снимка".to_string()));
    }
    let dir = snap_root.join(clean_id);
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ProfileConfig;

    #[test]
    fn snapshot_create_and_rollback_roundtrip() {
        let base = std::env::temp_dir().join(format!("antipod_snap_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let profiles_root = base.join("AntiPodProfiles");
        let mcp_path = profiles_root
            .join("work")
            .join("home")
            .join(".claude.json");
        fs::create_dir_all(mcp_path.parent().expect("parent")).expect("mkdir");
        fs::write(&mcp_path, r#"{"mcpServers":{"original":{"command":"ok"}}}"#).expect("write");

        let cfg_file = base.join("profiles.toml");
        fs::write(&cfg_file, "intercept_oauth = true\n").expect("write cfg");
        let custom_skills = base.join("store_custom_skills.json");
        let snap_root = base.join("snapshots");

        let mut cfg = AppConfig {
            profiles_root,
            ..AppConfig::default()
        };
        let mut p = ProfileConfig::default();
        p.name = "work".to_string();
        p.engine = EngineKind::ClaudeCode;
        cfg.profiles = vec![p];

        let info = create_snapshot_at(&cfg, "Тест перед MCP", "profile:work", &snap_root, &cfg_file, &custom_skills)
            .expect("create snap");
        assert_eq!(info.files_count, 2);

        fs::write(&mcp_path, r#"{"broken":true}"#).expect("corrupt");
        let restored = restore_snapshot_at(&info.id, &snap_root).expect("restore");
        assert_eq!(restored, 2);
        let after = fs::read_to_string(&mcp_path).expect("read");
        assert!(after.contains("original"));

        let _ = fs::remove_dir_all(&base);
    }
}
