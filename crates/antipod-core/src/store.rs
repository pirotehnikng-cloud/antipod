use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::config::{app_data_dir, AppConfig, EngineKind, ProfileConfig};
use crate::CoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoreKind {
    Skill,
    Mcp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoreItem {
    pub id: String,
    pub kind: StoreKind,
    pub name: String,
    pub summary: String,
    pub description: String,
    pub version: String,
    pub source: String,
    pub permissions: Vec<String>,
    pub token_estimate: usize,
    #[serde(default)]
    pub skill_markdown: Option<String>,
    #[serde(default)]
    pub mcp_command: Option<String>,
    #[serde(default)]
    pub mcp_args: Vec<String>,
    #[serde(default)]
    pub env_keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StoreCatalogEntry {
    #[serde(flatten)]
    pub item: StoreItem,
    pub installed_in: Vec<String>,
    pub cached: bool,
}

fn custom_skills_path() -> Result<PathBuf, CoreError> {
    Ok(app_data_dir()?.join("store_custom_skills.json"))
}

fn store_cache_dir() -> Result<PathBuf, CoreError> {
    Ok(app_data_dir()?.join("store_cache"))
}

fn builtin_catalog() -> Vec<StoreItem> {
    vec![
        StoreItem {
            id: "senior-code-review".to_string(),
            kind: StoreKind::Skill,
            name: "Senior Code Review".to_string(),
            summary: "Глубокое ревью багов, архитектуры и регрессий без переписывания лишнего.".to_string(),
            description: "Добавляет пошаговую инструкцию для агента: сначала поиск логических ошибок, гонок, утечек и дублирования, затем минимальный патч с проверкой edge-cases.".to_string(),
            version: "1.0.0".to_string(),
            source: "builtin".to_string(),
            permissions: vec!["Файлы".to_string()],
            token_estimate: 320,
            skill_markdown: Some("---\nname: senior-code-review\ndescription: Systematic code review focusing on bugs, edge cases, and minimal clean fixes.\n---\n\n# Senior Code Review\n\n1. Inspect changed files before suggesting edits.\n2. Check correctness, error handling, boundary conditions, and concurrency.\n3. Avoid rewriting unrelated code; keep diffs minimal and cohesive.\n4. Report only verified findings from actual files and command output.\n".to_string()),
            mcp_command: None,
            mcp_args: Vec::new(),
            env_keys: Vec::new(),
        },
        StoreItem {
            id: "youtube-shorts-script".to_string(),
            kind: StoreKind::Skill,
            name: "YouTube Shorts Сценарист".to_string(),
            summary: "Сценарии для Shorts: 2-сек хук, удержание, визуальные биты и CTA.".to_string(),
            description: "Структурирует генерацию коротких вертикальных видео под высокую досматриваемость: сильный открывающий хук, темп каждые 2–3 секунды, промты для сцен и субтитры.".to_string(),
            version: "1.0.0".to_string(),
            source: "builtin".to_string(),
            permissions: Vec::new(),
            token_estimate: 360,
            skill_markdown: Some("---\nname: youtube-shorts-script\ndescription: Structured short-form video scripting with strong hooks and pacing.\n---\n\n# YouTube Shorts Scriptwriter\n\n1. Hook (0-2s): Open with a surprising fact, conflict, or visual question.\n2. Pacing: Break script into 2-4 second beats with clear visual cues.\n3. Clarity: Keep narration punchy and conversational (130-150 WPM).\n4. Ending: Seamless loop or concise call-to-action.\n".to_string()),
            mcp_command: None,
            mcp_args: Vec::new(),
            env_keys: Vec::new(),
        },
        StoreItem {
            id: "safe-git-release".to_string(),
            kind: StoreKind::Skill,
            name: "Безопасный Git-релиз".to_string(),
            summary: "Чеклист коммита, тега, CHANGELOG и проверки CI перед публикацией.".to_string(),
            description: "Гарантирует, что агент не закоммитит секреты/.env, проверит git status/diff, синхронизирует версию и дождётся зелёного CI.".to_string(),
            version: "1.0.0".to_string(),
            source: "builtin".to_string(),
            permissions: vec!["Файлы".to_string(), "Терминал".to_string()],
            token_estimate: 290,
            skill_markdown: Some("---\nname: safe-git-release\ndescription: Safe release checklist for commits, version bumps, changelog, and CI checks.\n---\n\n# Safe Git Release\n\n1. Check `git status` and `git diff` to ensure no secrets or temp files are staged.\n2. Verify version numbers across Cargo.toml, package.json, and CHANGELOG.md.\n3. Run tests/build checks before pushing to main.\n4. Confirm CI/Release workflows succeed after push.\n".to_string()),
            mcp_command: None,
            mcp_args: Vec::new(),
            env_keys: Vec::new(),
        },
        StoreItem {
            id: "rust-tauri-debugger".to_string(),
            kind: StoreKind::Skill,
            name: "Rust + Tauri v2 Отладчик".to_string(),
            summary: "Диагностика borrow checker, Tauri IPC команд, Cargo-фич и сборки Windows.".to_string(),
            description: "Помогает быстрее чинить ошибки Rust (E0382/E0597/E0308), сигнатуры #[tauri::command] и связку React + invoke.".to_string(),
            version: "1.0.0".to_string(),
            source: "builtin".to_string(),
            permissions: vec!["Файлы".to_string(), "Терминал".to_string()],
            token_estimate: 340,
            skill_markdown: Some("---\nname: rust-tauri-debugger\ndescription: Diagnostics workflow for Rust, Tauri v2 IPC commands, and Windows builds.\n---\n\n# Rust & Tauri v2 Debugger\n\n1. Inspect compiler errors completely before editing.\n2. Verify `#[tauri::command]` registration inside `tauri::generate_handler![]`.\n3. Keep invoke argument names matched with TypeScript camelCase/snake_case.\n4. Run `cargo clippy` and `cargo test` after every fix.\n".to_string()),
            mcp_command: None,
            mcp_args: Vec::new(),
            env_keys: Vec::new(),
        },
        StoreItem {
            id: "compact-handoff".to_string(),
            kind: StoreKind::Skill,
            name: "Экономный конспект и Эстафета".to_string(),
            summary: "Сжатие длинного контекста в точный слепок без расхода лишних токенов.".to_string(),
            description: "Учит агента фиксировать только цель, изменённые файлы, текущие баги и следующий шаг для мгновенной передачи другому аккаунту или движку.".to_string(),
            version: "1.0.0".to_string(),
            source: "builtin".to_string(),
            permissions: Vec::new(),
            token_estimate: 250,
            skill_markdown: Some("---\nname: compact-handoff\ndescription: Compact context summarization for cross-account and cross-engine handoff.\n---\n\n# Compact Handoff\n\nSummarize work in 5 tight sections:\n1. Goal\n2. Modified Files (exact paths)\n3. Verified Facts / Test Results\n4. Open Blockers\n5. Exact Next Step\n".to_string()),
            mcp_command: None,
            mcp_args: Vec::new(),
            env_keys: Vec::new(),
        },
        StoreItem {
            id: "context7".to_string(),
            kind: StoreKind::Mcp,
            name: "Context7 Docs MCP".to_string(),
            summary: "Свежая документация и примеры кода для любых библиотек (Node/npx).".to_string(),
            description: "Официальный MCP от Upstash для поиска актуальных API и документации популярных фреймворков без устаревших галлюцинаций.".to_string(),
            version: "1.0.0".to_string(),
            source: "builtin".to_string(),
            permissions: vec!["Сеть".to_string(), "Терминал".to_string()],
            token_estimate: 650,
            skill_markdown: None,
            mcp_command: Some("npx".to_string()),
            mcp_args: vec!["-y".to_string(), "@upstash/context7-mcp".to_string()],
            env_keys: Vec::new(),
        },
        StoreItem {
            id: "github".to_string(),
            kind: StoreKind::Mcp,
            name: "GitHub MCP".to_string(),
            summary: "Работа с репозиториями, PR, Issues и логами Actions через API.".to_string(),
            description: "Позволяет агенту читать Issues, Pull Requests и статусы сборок GitHub напрямую через токен доступа.".to_string(),
            version: "1.0.0".to_string(),
            source: "builtin".to_string(),
            permissions: vec!["Сеть".to_string(), "API-ключ".to_string()],
            token_estimate: 900,
            skill_markdown: None,
            mcp_command: Some("npx".to_string()),
            mcp_args: vec!["-y".to_string(), "@modelcontextprotocol/server-github".to_string()],
            env_keys: vec!["GITHUB_PERSONAL_ACCESS_TOKEN".to_string()],
        },
        StoreItem {
            id: "playwright".to_string(),
            kind: StoreKind::Mcp,
            name: "Playwright Browser MCP".to_string(),
            summary: "Управление реальным браузером для тестов, скриншотов и веб-автоматизации.".to_string(),
            description: "Даёт агенту инструменты навигации, кликов, заполнения форм и проверки DOM через Playwright.".to_string(),
            version: "1.0.0".to_string(),
            source: "builtin".to_string(),
            permissions: vec!["Сеть".to_string(), "Терминал".to_string()],
            token_estimate: 850,
            skill_markdown: None,
            mcp_command: Some("npx".to_string()),
            mcp_args: vec!["-y".to_string(), "@playwright/mcp@latest".to_string()],
            env_keys: Vec::new(),
        },
        StoreItem {
            id: "antipod-memory".to_string(),
            kind: StoreKind::Mcp,
            name: "AntiPod Shared Memory".to_string(),
            summary: "Общая SQLite FTS5 база знаний для всех аккаунтов и движков.".to_string(),
            description: "Встроенный в AntiPod MCP-сервер (AntiPod.exe --mcp-memory) с инструментами memory_save, memory_search, memory_list и memory_delete.".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            source: "builtin".to_string(),
            permissions: vec!["Файлы".to_string()],
            token_estimate: 320,
            skill_markdown: None,
            mcp_command: Some("__ANTIPOD_EXE__".to_string()),
            mcp_args: vec!["--mcp-memory".to_string()],
            env_keys: Vec::new(),
        },
    ]
}

fn load_custom_skills() -> Vec<StoreItem> {
    let Ok(path) = custom_skills_path() else {
        return Vec::new();
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<StoreItem>>(&raw).unwrap_or_default()
}

fn save_custom_skills(items: &[StoreItem]) -> Result<(), CoreError> {
    let path = custom_skills_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let formatted = serde_json::to_string_pretty(items)?;
    fs::write(path, formatted)?;
    Ok(())
}

fn all_store_items() -> Vec<StoreItem> {
    let mut list = builtin_catalog();
    list.extend(load_custom_skills());
    list
}

fn skill_paths_for_profile(profile_home: &Path, id: &str) -> [PathBuf; 2] {
    [
        profile_home
            .join(".gemini")
            .join("antigravity")
            .join("skills")
            .join(id)
            .join("SKILL.md"),
        profile_home
            .join(".gemini")
            .join("config")
            .join("skills")
            .join(id)
            .join("SKILL.md"),
    ]
}

fn mcp_config_paths_for_profile(profile_home: &Path, engine: EngineKind) -> Vec<PathBuf> {
    match engine {
        EngineKind::Antigravity | EngineKind::CustomCli => vec![
            profile_home
                .join(".gemini")
                .join("antigravity")
                .join("mcp_config.json"),
            profile_home
                .join(".gemini")
                .join("config")
                .join("mcp_config.json"),
        ],
        EngineKind::ClaudeCode => vec![profile_home.join(".claude.json")],
        EngineKind::Cursor => vec![profile_home.join(".cursor").join("mcp.json")],
        EngineKind::Opencode => vec![profile_home
            .join(".config")
            .join("opencode")
            .join("opencode.json")],
        EngineKind::Codex => vec![profile_home.join(".codex").join("config.toml")],
    }
}

fn is_item_installed_in_profile(cfg: &AppConfig, profile: &ProfileConfig, item: &StoreItem) -> bool {
    let home = cfg.profiles_root.join(&profile.name).join("home");
    match item.kind {
        StoreKind::Skill => skill_paths_for_profile(&home, &item.id)
            .iter()
            .any(|p| p.is_file()),
        StoreKind::Mcp => {
            for p in mcp_config_paths_for_profile(&home, profile.engine) {
                let Ok(raw) = fs::read_to_string(&p) else {
                    continue;
                };
                if p.extension().and_then(|e| e.to_str()) == Some("toml") {
                    if raw.contains(&format!("[mcp_servers.{}]", item.id)) {
                        return true;
                    }
                } else if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                    let key = if profile.engine == EngineKind::Opencode {
                        "mcp"
                    } else {
                        "mcpServers"
                    };
                    if val
                        .get(key)
                        .and_then(|m| m.get(&item.id))
                        .is_some()
                    {
                        return true;
                    }
                }
            }
            false
        }
    }
}

fn cache_item_locally(item: &StoreItem) -> bool {
    let Ok(cache_root) = store_cache_dir() else {
        return false;
    };
    let item_file = cache_root.join(format!("{}.json", item.id));
    if item_file.is_file() {
        return true;
    }
    let _ = fs::create_dir_all(&cache_root);
    if let Ok(json_str) = serde_json::to_string_pretty(item) {
        let _ = fs::write(&item_file, json_str);
    }
    item_file.is_file()
}

fn is_item_cached(id: &str) -> bool {
    store_cache_dir()
        .map(|d| d.join(format!("{id}.json")).is_file())
        .unwrap_or(false)
}

pub fn list_store_catalog(cfg: &AppConfig) -> Vec<StoreCatalogEntry> {
    all_store_items()
        .into_iter()
        .map(|item| {
            let installed_in: Vec<String> = cfg
                .profiles
                .iter()
                .filter(|p| is_item_installed_in_profile(cfg, p, &item))
                .map(|p| p.name.clone())
                .collect();
            let cached = item.source == "builtin" || is_item_cached(&item.id);
            StoreCatalogEntry {
                item,
                installed_in,
                cached,
            }
        })
        .collect()
}

fn resolve_target_profiles<'a>(
    cfg: &'a AppConfig,
    target: &str,
) -> Result<Vec<&'a ProfileConfig>, CoreError> {
    let clean = target.trim();
    if clean.is_empty() || clean == "global" {
        return Ok(cfg.profiles.iter().collect());
    }
    if let Some(tag) = clean.strip_prefix("tag:") {
        let t = tag.trim();
        let matched: Vec<&ProfileConfig> = cfg
            .profiles
            .iter()
            .filter(|p| p.tags.iter().any(|pt| pt.eq_ignore_ascii_case(t)))
            .collect();
        if matched.is_empty() {
            return Err(CoreError::Config(format!(
                "Нет профилей с тегом '{t}'"
            )));
        }
        return Ok(matched);
    }
    if let Some(name) = clean.strip_prefix("profile:") {
        let n = name.trim();
        let found = cfg
            .profiles
            .iter()
            .find(|p| p.name == n)
            .ok_or_else(|| CoreError::ProfileNotFound(n.to_string()))?;
        return Ok(vec![found]);
    }
    let found = cfg
        .profiles
        .iter()
        .find(|p| p.name == clean)
        .ok_or_else(|| CoreError::ProfileNotFound(clean.to_string()))?;
    Ok(vec![found])
}

fn resolve_mcp_command(raw_cmd: &str) -> String {
    if raw_cmd == "__ANTIPOD_EXE__" {
        return std::env::current_exe()
            .map(|p| p.to_string_lossy().trim_start_matches(r"\\?\").to_string())
            .unwrap_or_else(|_| "AntiPod.exe".to_string());
    }
    raw_cmd.to_string()
}

fn upsert_json_mcp_file(
    cfg_path: &Path,
    server_id: &str,
    entry: Option<Value>,
    top_key: &str,
) -> Result<(), CoreError> {
    if let Some(parent) = cfg_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut root: Value = if cfg_path.exists() {
        let raw = fs::read_to_string(cfg_path)?;
        serde_json::from_str(&raw).unwrap_or_else(|_| Value::Object(Map::new()))
    } else {
        Value::Object(Map::new())
    };
    if !root.is_object() {
        root = Value::Object(Map::new());
    }
    let obj = root.as_object_mut().expect("object");
    if !obj.get(top_key).is_some_and(Value::is_object) {
        obj.insert(top_key.to_string(), Value::Object(Map::new()));
    }
    if let Some(map) = obj.get_mut(top_key).and_then(Value::as_object_mut) {
        if let Some(val) = entry {
            map.insert(server_id.to_string(), val);
        } else {
            map.remove(server_id);
        }
    }
    fs::write(cfg_path, serde_json::to_string_pretty(&root)?)?;
    Ok(())
}

pub fn install_store_item_to_target(
    cfg: &AppConfig,
    item_id: &str,
    target: &str,
    env_values: &HashMap<String, String>,
) -> Result<usize, CoreError> {
    let item = all_store_items()
        .into_iter()
        .find(|x| x.id == item_id)
        .ok_or_else(|| CoreError::Config(format!("Элемент Store '{item_id}' не найден")))?;
    let _ = crate::snapshot::create_snapshot(
        cfg,
        &format!("Автоснимок перед установкой \"{}\"", item.name),
        target,
    );
    cache_item_locally(&item);

    let targets = resolve_target_profiles(cfg, target)?;
    let mut count = 0usize;

    for profile in targets {
        let home = cfg.profiles_root.join(&profile.name).join("home");
        match item.kind {
            StoreKind::Skill => {
                let md = item.skill_markdown.as_deref().unwrap_or("");
                for p in skill_paths_for_profile(&home, &item.id) {
                    if let Some(parent) = p.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    fs::write(&p, md)?;
                }
                count += 1;
            }
            StoreKind::Mcp => {
                let cmd_raw = item.mcp_command.as_deref().unwrap_or("npx");
                let resolved_cmd = resolve_mcp_command(cmd_raw);
                let mut clean_env = Map::new();
                for (k, v) in env_values {
                    let kt = k.trim();
                    let vt = v.trim();
                    if !kt.is_empty() && !vt.is_empty() {
                        clean_env.insert(kt.to_string(), Value::String(vt.to_string()));
                    }
                }

                for p in mcp_config_paths_for_profile(&home, profile.engine) {
                    if p.extension().and_then(|e| e.to_str()) == Some("toml") {
                        if let Some(parent) = p.parent() {
                            fs::create_dir_all(parent)?;
                        }
                        let mut raw = fs::read_to_string(&p).unwrap_or_default();
                        let header = format!("[mcp_servers.{}]", item.id);
                        if !raw.contains(&header) {
                            let esc_cmd = resolved_cmd.replace('\\', "\\\\");
                            let args_toml = item
                                .mcp_args
                                .iter()
                                .map(|a| format!("\"{}\"", a.replace('\\', "\\\\")))
                                .collect::<Vec<_>>()
                                .join(", ");
                            if !raw.is_empty() && !raw.ends_with('\n') {
                                raw.push('\n');
                            }
                            raw.push_str(&format!(
                                "\n{header}\ncommand = \"{esc_cmd}\"\nargs = [{args_toml}]\n"
                            ));
                            fs::write(&p, raw)?;
                        }
                    } else if profile.engine == EngineKind::Opencode {
                        let mut full_cmd = vec![resolved_cmd.clone()];
                        full_cmd.extend(item.mcp_args.clone());
                        let mut entry = json!({
                            "type": "local",
                            "command": full_cmd,
                            "enabled": true
                        });
                        if !clean_env.is_empty() {
                            entry["environment"] = Value::Object(clean_env.clone());
                        }
                        upsert_json_mcp_file(&p, &item.id, Some(entry), "mcp")?;
                    } else {
                        let mut entry = json!({
                            "command": resolved_cmd,
                            "args": item.mcp_args,
                        });
                        if !clean_env.is_empty() {
                            entry["env"] = Value::Object(clean_env.clone());
                        }
                        upsert_json_mcp_file(&p, &item.id, Some(entry), "mcpServers")?;
                    }
                }
                count += 1;
            }
        }
    }

    Ok(count)
}

pub fn uninstall_store_item_from_target(
    cfg: &AppConfig,
    item_id: &str,
    target: &str,
) -> Result<usize, CoreError> {
    let item = all_store_items()
        .into_iter()
        .find(|x| x.id == item_id)
        .ok_or_else(|| CoreError::Config(format!("Элемент Store '{item_id}' не найден")))?;
    let _ = crate::snapshot::create_snapshot(
        cfg,
        &format!("Автоснимок перед удалением \"{}\"", item.name),
        target,
    );
    let targets = resolve_target_profiles(cfg, target)?;
    let mut count = 0usize;

    for profile in targets {
        let home = cfg.profiles_root.join(&profile.name).join("home");
        match item.kind {
            StoreKind::Skill => {
                for p in skill_paths_for_profile(&home, &item.id) {
                    if let Some(skill_dir) = p.parent() {
                        if skill_dir.exists() {
                            let _ = fs::remove_dir_all(skill_dir);
                        }
                    }
                }
                count += 1;
            }
            StoreKind::Mcp => {
                for p in mcp_config_paths_for_profile(&home, profile.engine) {
                    if p.extension().and_then(|e| e.to_str()) == Some("toml") {
                        continue;
                    }
                    let top_key = if profile.engine == EngineKind::Opencode {
                        "mcp"
                    } else {
                        "mcpServers"
                    };
                    if p.is_file() {
                        let _ = upsert_json_mcp_file(&p, &item.id, None, top_key);
                    }
                }
                count += 1;
            }
        }
    }

    Ok(count)
}

pub fn create_custom_skill(
    name: &str,
    summary: &str,
    markdown: &str,
    permissions: Vec<String>,
) -> Result<StoreItem, CoreError> {
    let clean_name = name.trim();
    let clean_md = markdown.trim();
    if clean_name.is_empty() || clean_md.is_empty() {
        return Err(CoreError::Config(
            "Название и текст скилла (SKILL.md) не могут быть пустыми".to_string(),
        ));
    }
    let slug: String = clean_name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let id = if slug.is_empty() {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("custom-{ts}")
    } else {
        format!("user-{slug}")
    };

    let token_estimate = (clean_md.chars().count() / 4).max(40);
    let item = StoreItem {
        id: id.clone(),
        kind: StoreKind::Skill,
        name: clean_name.to_string(),
        summary: if summary.trim().is_empty() {
            "Пользовательский скилл из чата".to_string()
        } else {
            summary.trim().to_string()
        },
        description: "Сохранённый пользовательский сценарий (`SKILL.md`), готовый к установке в любые профили и движки.".to_string(),
        version: "1.0.0".to_string(),
        source: "user".to_string(),
        permissions,
        token_estimate,
        skill_markdown: Some(clean_md.to_string()),
        mcp_command: None,
        mcp_args: Vec::new(),
        env_keys: Vec::new(),
    };

    let mut existing = load_custom_skills();
    existing.retain(|x| x.id != id);
    existing.push(item.clone());
    save_custom_skills(&existing)?;
    cache_item_locally(&item);
    Ok(item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_skill_install_and_uninstall_roundtrip() {
        let base = std::env::temp_dir().join(format!("antipod_store_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let mut cfg = AppConfig::default();
        cfg.profiles_root = base.join("profiles");

        let installed = install_store_item_to_target(
            &cfg,
            "senior-code-review",
            "profile:personal",
            &HashMap::new(),
        )
        .expect("install skill");
        assert_eq!(installed, 1);

        let catalog = list_store_catalog(&cfg);
        let entry = catalog
            .iter()
            .find(|e| e.item.id == "senior-code-review")
            .expect("entry");
        assert_eq!(entry.installed_in, vec!["personal".to_string()]);

        uninstall_store_item_from_target(&cfg, "senior-code-review", "profile:personal")
            .expect("uninstall skill");
        let catalog2 = list_store_catalog(&cfg);
        let entry2 = catalog2
            .iter()
            .find(|e| e.item.id == "senior-code-review")
            .expect("entry2");
        assert!(entry2.installed_in.is_empty());

        let _ = fs::remove_dir_all(&base);
    }
}
