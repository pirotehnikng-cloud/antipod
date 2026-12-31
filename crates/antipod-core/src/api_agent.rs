use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::config::{upsert_api_provider, ApiProviderEntry, AppConfig};
use crate::memory::{
    claim_agent_task, complete_agent_task, get_project_brief, list_agent_tasks, save_memory,
    search_memories, set_agent_task_stage,
};
use crate::proxy::{ProxyBridge, ProxyConfig};
use crate::CoreError;

const MAX_READ_LINES: usize = 250;
const MAX_SEARCH_HITS: usize = 40;
const MAX_CMD_OUTPUT_CHARS: usize = 6000;

#[derive(Debug, Clone, Serialize)]
pub struct ApiProviderTestResult {
    pub ok: bool,
    pub latency_ms: u64,
    pub reply_preview: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentStepTrace {
    pub step: usize,
    pub kind: String,
    pub tool_name: Option<String>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApiAgentRunResult {
    pub provider_name: String,
    pub model: String,
    pub final_answer: String,
    pub steps_taken: usize,
    pub latency_ms: u64,
    pub used_tools: bool,
    pub steps: Vec<AgentStepTrace>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApiAgentRunRequest {
    pub provider_id: String,
    pub workspace_path: String,
    pub prompt: String,
    pub scope: Option<String>,
    pub proxy_url: Option<String>,
    pub task_id: Option<i64>,
    pub assignee_name: Option<String>,
    pub allow_write: bool,
    pub allow_shell: bool,
    pub max_steps: Option<usize>,
}

fn chat_completions_endpoint(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.ends_with("/chat/completions") {
        trimmed.to_string()
    } else if trimmed.ends_with("/v1") || trimmed.ends_with("/openai") {
        format!("{trimmed}/chat/completions")
    } else if trimmed.contains("/v1/") {
        format!("{trimmed}/chat/completions")
    } else {
        format!("{trimmed}/v1/chat/completions")
    }
}

fn curl_post_json(
    endpoint: &str,
    api_key: &str,
    body: &Value,
    proxy_url: Option<&str>,
    timeout_secs: u64,
) -> Result<(u16, String), CoreError> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = env::temp_dir().join(format!("antipod_api_{}_{}", std::process::id(), nonce));
    fs::create_dir_all(&tmp_dir)?;

    let body_path = tmp_dir.join("body.json");
    let cfg_path = tmp_dir.join("curl.cfg");
    fs::write(&body_path, serde_json::to_vec(body)?)?;

    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let mut curl_cfg = String::new();
    curl_cfg.push_str("header = \"Content-Type: application/json\"\n");
    if !api_key.trim().is_empty() {
        curl_cfg.push_str(&format!(
            "header = \"Authorization: Bearer {}\"\n",
            esc(api_key.trim())
        ));
    }
    if let Some(px) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        curl_cfg.push_str(&format!("proxy = \"{}\"\n", esc(px)));
    }
    fs::write(&cfg_path, curl_cfg)?;

    let mut cmd = Command::new("curl");
    cmd.args(["-sS", "-X", "POST", "--max-time"])
        .arg(timeout_secs.to_string())
        .arg("-K")
        .arg(&cfg_path)
        .arg("--data-binary")
        .arg(format!("@{}", body_path.display()))
        .args(["-w", "\n__HTTP_CODE__:%{http_code}"])
        .arg(endpoint);

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd.output();
    let _ = fs::remove_dir_all(&tmp_dir);

    let out = output.map_err(|e| {
        CoreError::Process(format!("Не удалось выполнить curl для API-запроса: {e}"))
    })?;

    if !out.status.success() && out.stdout.is_empty() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(CoreError::Process(format!(
            "Сетевая ошибка API ({}): {}",
            endpoint,
            if stderr.is_empty() {
                "нет ответа".to_string()
            } else {
                stderr
            }
        )));
    }

    let raw = String::from_utf8_lossy(&out.stdout).to_string();
    let marker = "\n__HTTP_CODE__:";
    if let Some(idx) = raw.rfind(marker) {
        let body_text = raw[..idx].to_string();
        let code_str = raw[idx + marker.len()..].trim();
        let code = code_str.parse::<u16>().unwrap_or(0);
        Ok((code, body_text))
    } else {
        Ok((200, raw))
    }
}

struct OptionalBridge {
    _bridge: Option<ProxyBridge>,
    local_url: Option<String>,
}

fn prepare_proxy_for_api(raw_proxy: Option<&str>) -> Result<OptionalBridge, CoreError> {
    let Some(trimmed) = raw_proxy.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(OptionalBridge {
            _bridge: None,
            local_url: None,
        });
    };
    let parsed = ProxyConfig::parse(trimmed)?;
    let bridge = ProxyBridge::start(parsed)?;
    let local_url = bridge.local_url();
    Ok(OptionalBridge {
        _bridge: Some(bridge),
        local_url: Some(local_url),
    })
}

pub fn test_api_provider(
    provider: &ApiProviderEntry,
    proxy_url: Option<&str>,
) -> Result<ApiProviderTestResult, CoreError> {
    let start = Instant::now();
    let px = prepare_proxy_for_api(proxy_url)?;
    let endpoint = chat_completions_endpoint(&provider.base_url);
    let payload = json!({
        "model": provider.model.trim(),
        "messages": [
            { "role": "user", "content": "Reply with one short word: OK" }
        ],
        "max_tokens": 20,
        "temperature": 0.0
    });

    let (code, body) = curl_post_json(
        &endpoint,
        &provider.api_key,
        &payload,
        px.local_url.as_deref(),
        35,
    )?;
    let latency_ms = start.elapsed().as_millis() as u64;

    if code >= 400 || code == 0 {
        let preview: String = body.chars().take(240).collect();
        return Err(CoreError::Config(format!(
            "API вернул HTTP {code}: {preview}"
        )));
    }

    let parsed: Value = serde_json::from_str(&body).map_err(|e| {
        let preview: String = body.chars().take(200).collect();
        CoreError::Config(format!("Некорректный JSON от API ({e}): {preview}"))
    })?;
    let reply = parsed["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("OK")
        .trim()
        .chars()
        .take(120)
        .collect::<String>();

    Ok(ApiProviderTestResult {
        ok: true,
        latency_ms,
        reply_preview: if reply.is_empty() {
            "OK".to_string()
        } else {
            reply
        },
    })
}

fn parse_custom_models_json(raw: &str) -> Vec<ApiProviderEntry> {
    let Ok(val) = serde_json::from_str::<Value>(raw) else {
        return Vec::new();
    };
    let arr: Vec<Value> = if let Some(list) = val.as_array() {
        list.clone()
    } else if let Some(list) = val.get("providers").and_then(Value::as_array) {
        list.clone()
    } else {
        Vec::new()
    };

    let mut out = Vec::new();
    for (idx, item) in arr.iter().enumerate() {
        let base_url = item
            .get("baseUrl")
            .or_else(|| item.get("base_url"))
            .or_else(|| item.get("url"))
            .or_else(|| item.get("endpoint"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if base_url.is_empty() {
            continue;
        }
        let api_key = item
            .get("apiKey")
            .or_else(|| item.get("api_key"))
            .or_else(|| item.get("key"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let name = item
            .get("name")
            .or_else(|| item.get("label"))
            .or_else(|| item.get("provider"))
            .and_then(Value::as_str)
            .unwrap_or("Imported Provider")
            .trim()
            .to_string();
        let mut model = item
            .get("model")
            .or_else(|| item.get("modelId"))
            .or_else(|| item.get("model_id"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if model.is_empty() {
            if let Some(first) = item
                .get("models")
                .and_then(Value::as_array)
                .and_then(|m| m.first())
            {
                model = first
                    .as_str()
                    .or_else(|| first.get("id").and_then(Value::as_str))
                    .or_else(|| first.get("name").and_then(Value::as_str))
                    .unwrap_or("")
                    .trim()
                    .to_string();
            }
        }
        if model.is_empty() {
            continue;
        }
        let site_url = item
            .get("siteUrl")
            .or_else(|| item.get("site_url"))
            .or_else(|| item.get("homepage"))
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let slug: String = format!("{name}-{model}")
            .to_ascii_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        out.push(ApiProviderEntry {
            id: format!("cm-{idx}-{}", slug.trim_matches('-')),
            name,
            base_url,
            api_key,
            model,
            site_url,
            note: Some("Импорт из Custom Models".to_string()),
        });
    }
    out
}

pub fn import_custom_models_providers(cfg: &AppConfig) -> Result<usize, CoreError> {
    let mut candidate_files = Vec::new();
    if let Ok(home) = env::var("USERPROFILE").or_else(|_| env::var("HOME")) {
        let h = PathBuf::from(home);
        candidate_files.push(
            h.join(".gemini")
                .join("config")
                .join("plugins")
                .join("custom-models")
                .join("providers.json"),
        );
        candidate_files.push(
            h.join(".gemini")
                .join("antigravity")
                .join("plugins")
                .join("custom-models")
                .join("providers.json"),
        );
    }
    for p in &cfg.profiles {
        let ph = cfg.profiles_root.join(&p.name).join("home");
        candidate_files.push(
            ph.join(".gemini")
                .join("config")
                .join("plugins")
                .join("custom-models")
                .join("providers.json"),
        );
    }

    let mut seen: HashSet<String> = cfg
        .api_providers
        .iter()
        .map(|x| format!("{}|{}", x.base_url.trim(), x.model.trim()))
        .collect();
    let mut imported = 0usize;

    for f in candidate_files {
        let Ok(raw) = fs::read_to_string(&f) else {
            continue;
        };
        for entry in parse_custom_models_json(&raw) {
            let key = format!("{}|{}", entry.base_url.trim(), entry.model.trim());
            if seen.contains(&key) {
                continue;
            }
            seen.insert(key);
            upsert_api_provider(entry)?;
            imported += 1;
        }
    }

    Ok(imported)
}

fn resolve_safe_path(workspace: &Path, rel_or_sub: &str) -> Result<PathBuf, CoreError> {
    let clean = rel_or_sub.trim();
    let mut acc = workspace.to_path_buf();
    if clean.is_empty() || clean == "." {
        return Ok(acc);
    }
    let p = Path::new(clean);
    for comp in p.components() {
        match comp {
            Component::Normal(seg) => acc.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(CoreError::Config(format!(
                    "Запрещён выход за пределы рабочей папки: '{clean}'"
                )));
            }
        }
    }
    Ok(acc)
}

fn collect_tree(root: &Path, cur: &Path, depth: usize, max_depth: usize, lines: &mut Vec<String>) {
    if depth > max_depth || lines.len() >= 200 {
        return;
    }
    let Ok(entries) = fs::read_dir(cur) else {
        return;
    };
    let mut list: Vec<_> = entries.flatten().collect();
    list.sort_by_key(|e| e.file_name());
    for entry in list {
        if lines.len() >= 200 {
            break;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" || name == "target" || name == "node_modules" || name == ".venv" {
            continue;
        }
        let path = entry.path();
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_dir() {
            lines.push(format!("{rel}/"));
            collect_tree(root, &path, depth + 1, max_depth, lines);
        } else {
            lines.push(rel);
        }
    }
}

fn search_in_dir(
    root: &Path,
    cur: &Path,
    needle_lower: &str,
    hits: &mut Vec<String>,
) {
    if hits.len() >= MAX_SEARCH_HITS {
        return;
    }
    let Ok(entries) = fs::read_dir(cur) else {
        return;
    };
    for entry in entries.flatten() {
        if hits.len() >= MAX_SEARCH_HITS {
            break;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name == ".git" || name == "target" || name == "node_modules" || name == ".venv" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            search_in_dir(root, &path, needle_lower, hits);
        } else if path.is_file() {
            if entry.metadata().is_ok_and(|m| m.len() > 512 * 1024) {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            for (idx, line) in text.lines().enumerate() {
                if line.to_ascii_lowercase().contains(needle_lower) {
                    let snippet: String = line.trim().chars().take(120).collect();
                    hits.push(format!("{rel}:{}: {snippet}", idx + 1));
                    if hits.len() >= MAX_SEARCH_HITS {
                        break;
                    }
                }
            }
        }
    }
}

fn agent_tool_definitions(allow_write: bool, allow_shell: bool) -> Value {
    let mut tools = vec![
        json!({
            "type": "function",
            "function": {
                "name": "list_dir",
                "description": "List files and folders inside the workspace directory.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string", "description": "Relative subpath (empty for root)" },
                        "max_depth": { "type": "integer", "description": "Max folder depth (default 2)" }
                    }
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "read_file",
                "description": "Read a line range from a file inside the workspace.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" },
                        "start_line": { "type": "integer" },
                        "end_line": { "type": "integer" }
                    },
                    "required": ["path"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "search_text",
                "description": "Search for a text substring across workspace files.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "subpath": { "type": "string" }
                    },
                    "required": ["query"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "memory_search",
                "description": "Search AntiPod shared memory cards across all accounts.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" }
                    },
                    "required": ["query"]
                }
            }
        }),
        json!({
            "type": "function",
            "function": {
                "name": "memory_save",
                "description": "Save a summary or architectural note into AntiPod shared memory.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "title": { "type": "string" },
                        "content": { "type": "string" },
                        "scope": { "type": "string" }
                    },
                    "required": ["title", "content"]
                }
            }
        }),
    ];

    if allow_write {
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "write_file",
                "description": "Create or overwrite a file in the workspace.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" },
                        "content": { "type": "string" }
                    },
                    "required": ["path", "content"]
                }
            }
        }));
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "edit_file",
                "description": "Replace an exact substring inside an existing workspace file.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" },
                        "target": { "type": "string" },
                        "replacement": { "type": "string" }
                    },
                    "required": ["path", "target", "replacement"]
                }
            }
        }));
    }

    if allow_shell {
        tools.push(json!({
            "type": "function",
            "function": {
                "name": "run_command",
                "description": "Execute a shell command inside the workspace (e.g. tests or build check).",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "command": { "type": "string" }
                    },
                    "required": ["command"]
                }
            }
        }));
    }

    Value::Array(tools)
}

fn execute_agent_tool(
    name: &str,
    args: &Value,
    workspace: &Path,
    allow_write: bool,
    allow_shell: bool,
    actor: &str,
) -> (String, String) {
    match name {
        "list_dir" => {
            let sub = args.get("path").and_then(Value::as_str).unwrap_or("");
            let max_depth = args
                .get("max_depth")
                .and_then(Value::as_u64)
                .map(|n| n.clamp(1, 4) as usize)
                .unwrap_or(2);
            match resolve_safe_path(workspace, sub) {
                Ok(dir) => {
                    let mut lines = Vec::new();
                    collect_tree(workspace, &dir, 0, max_depth, &mut lines);
                    let summary = format!("{} -> {} entries", sub, lines.len());
                    (lines.join("\n"), summary)
                }
                Err(e) => (e.to_string(), e.to_string()),
            }
        }
        "read_file" => {
            let rel = args.get("path").and_then(Value::as_str).unwrap_or("");
            let start = args
                .get("start_line")
                .and_then(Value::as_u64)
                .map(|n| n.max(1) as usize)
                .unwrap_or(1);
            let end = args
                .get("end_line")
                .and_then(Value::as_u64)
                .map(|n| n as usize)
                .unwrap_or(start + MAX_READ_LINES - 1)
                .min(start + MAX_READ_LINES - 1);
            match resolve_safe_path(workspace, rel).and_then(|p| Ok((p.clone(), fs::read_to_string(&p)?))) {
                Ok((_, content)) => {
                    let slice: Vec<String> = content
                        .lines()
                        .enumerate()
                        .filter(|(i, _)| {
                            let ln = i + 1;
                            ln >= start && ln <= end
                        })
                        .map(|(i, l)| format!("{}: {l}", i + 1))
                        .collect();
                    (
                        slice.join("\n"),
                        format!("{rel} ({start}..{end}, {} lines)", slice.len()),
                    )
                }
                Err(e) => (format!("Error reading {rel}: {e}"), format!("error: {rel}")),
            }
        }
        "search_text" => {
            let q = args.get("query").and_then(Value::as_str).unwrap_or("").trim();
            let sub = args.get("subpath").and_then(Value::as_str).unwrap_or("");
            if q.is_empty() {
                return ("Empty query".to_string(), "empty query".to_string());
            }
            match resolve_safe_path(workspace, sub) {
                Ok(dir) => {
                    let mut hits = Vec::new();
                    search_in_dir(workspace, &dir, &q.to_ascii_lowercase(), &mut hits);
                    let cnt = hits.len();
                    (
                        if cnt == 0 {
                            "No matches".to_string()
                        } else {
                            hits.join("\n")
                        },
                        format!("'{q}' -> {cnt} hits"),
                    )
                }
                Err(e) => (e.to_string(), e.to_string()),
            }
        }
        "write_file" => {
            if !allow_write {
                return ("File writes disabled".to_string(), "blocked (read-only)".to_string());
            }
            let rel = args.get("path").and_then(Value::as_str).unwrap_or("");
            let content = args.get("content").and_then(Value::as_str).unwrap_or("");
            match resolve_safe_path(workspace, rel) {
                Ok(p) => {
                    if let Some(parent) = p.parent() {
                        let _ = fs::create_dir_all(parent);
                    }
                    match fs::write(&p, content) {
                        Ok(_) => (
                            format!("Wrote {} bytes to {rel}", content.len()),
                            format!("wrote {rel} ({} bytes)", content.len()),
                        ),
                        Err(e) => (format!("Write failed: {e}"), format!("write err: {rel}")),
                    }
                }
                Err(e) => (e.to_string(), e.to_string()),
            }
        }
        "edit_file" => {
            if !allow_write {
                return ("File edits disabled".to_string(), "blocked (read-only)".to_string());
            }
            let rel = args.get("path").and_then(Value::as_str).unwrap_or("");
            let target = args.get("target").and_then(Value::as_str).unwrap_or("");
            let replacement = args.get("replacement").and_then(Value::as_str).unwrap_or("");
            match resolve_safe_path(workspace, rel).and_then(|p| Ok((p.clone(), fs::read_to_string(&p)?))) {
                Ok((p, existing)) => {
                    if target.is_empty() || !existing.contains(target) {
                        return (
                            format!("Target text not found in {rel}"),
                            format!("edit miss: {rel}"),
                        );
                    }
                    let updated = existing.replacen(target, replacement, 1);
                    match fs::write(&p, updated) {
                        Ok(_) => (
                            format!("Edited {rel} successfully"),
                            format!("edited {rel}"),
                        ),
                        Err(e) => (format!("Save failed: {e}"), format!("edit err: {rel}")),
                    }
                }
                Err(e) => (format!("Edit error: {e}"), format!("edit err: {rel}")),
            }
        }
        "run_command" => {
            if !allow_shell {
                return ("Shell commands disabled".to_string(), "blocked (no shell)".to_string());
            }
            let raw_cmd = args.get("command").and_then(Value::as_str).unwrap_or("").trim();
            if raw_cmd.is_empty() {
                return ("Empty command".to_string(), "empty cmd".to_string());
            }
            let mut cmd = if cfg!(target_os = "windows") {
                let mut c = Command::new("cmd");
                c.args(["/C", raw_cmd]);
                c
            } else {
                let mut c = Command::new("sh");
                c.args(["-c", raw_cmd]);
                c
            };
            cmd.current_dir(workspace);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                cmd.creation_flags(CREATE_NO_WINDOW);
            }
            match cmd.output() {
                Ok(out) => {
                    let combined = format!(
                        "exit={}\n{}{}",
                        out.status.code().unwrap_or(-1),
                        String::from_utf8_lossy(&out.stdout),
                        String::from_utf8_lossy(&out.stderr)
                    );
                    let trimmed: String = combined.chars().take(MAX_CMD_OUTPUT_CHARS).collect();
                    (
                        trimmed,
                        format!("{raw_cmd} (exit {:?})", out.status.code()),
                    )
                }
                Err(e) => (format!("Exec failed: {e}"), format!("cmd err: {raw_cmd}")),
            }
        }
        "memory_search" => {
            let q = args.get("query").and_then(Value::as_str).unwrap_or("");
            match search_memories(q, None, 10) {
                Ok(cards) => (
                    serde_json::to_string_pretty(&cards).unwrap_or_default(),
                    format!("memory_search('{q}') -> {} hits", cards.len()),
                ),
                Err(e) => (e.to_string(), "memory_search err".to_string()),
            }
        }
        "memory_save" => {
            let title = args.get("title").and_then(Value::as_str).unwrap_or("");
            let content = args.get("content").and_then(Value::as_str).unwrap_or("");
            let scope = args.get("scope").and_then(Value::as_str).unwrap_or("global");
            match save_memory(scope, title, content, "api-agent", actor) {
                Ok(id) => (
                    format!("Saved memory card #{id}"),
                    format!("saved memory #{id}: {title}"),
                ),
                Err(e) => (e.to_string(), "memory_save err".to_string()),
            }
        }
        other => (format!("Unknown tool: {other}"), format!("unknown: {other}")),
    }
}

pub fn run_api_agent(cfg: &AppConfig, req: &ApiAgentRunRequest) -> Result<ApiAgentRunResult, CoreError> {
    let provider = cfg
        .api_providers
        .iter()
        .find(|p| p.id == req.provider_id)
        .ok_or_else(|| CoreError::Config("Выбранный API-провайдер не найден".to_string()))?;

    let workspace = PathBuf::from(req.workspace_path.trim());
    if !workspace.is_dir() {
        return Err(CoreError::Config(format!(
            "Рабочая папка не найдена: {}",
            workspace.display()
        )));
    }
    let prompt_clean = req.prompt.trim();
    if prompt_clean.is_empty() {
        return Err(CoreError::Config("Задание для агента не может быть пустым".to_string()));
    }

    let started = Instant::now();
    let px = prepare_proxy_for_api(req.proxy_url.as_deref())?;
    let endpoint = chat_completions_endpoint(&provider.base_url);
    let actor = req
        .assignee_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&provider.name);

    let scope_clean = req
        .scope
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("global");

    let mut sys_parts = vec![
        format!(
            "You are an autonomous coding agent running inside AntiPod on workspace '{}'. \
             Reply in the user's language (concisely and accurately). \
             Verify facts from files before reporting them.",
            workspace.display()
        ),
    ];
    if let Ok(Some(brief)) = get_project_brief(scope_clean) {
        if !brief.goal.is_empty() || !brief.rules.is_empty() {
            sys_parts.push(format!(
                "Project Brief [{}]:\nGoal: {}\nRules: {}",
                brief.scope, brief.goal, brief.rules
            ));
        }
    }

    let mut task_ctx = String::new();
    if let Some(tid) = req.task_id {
        if let Ok(all) = list_agent_tasks(None, None, 100) {
            if let Some(t) = all.into_iter().find(|x| x.id == tid) {
                if t.status == "open" {
                    let _ = claim_agent_task(tid, actor, None, None);
                }
                task_ctx = format!(
                    "\n\nAssigned Team Task #{}: {}\nDetails: {}",
                    t.id, t.title, t.description
                );
            }
        }
    }

    let mut messages = vec![
        json!({ "role": "system", "content": sys_parts.join("\n\n") }),
        json!({ "role": "user", "content": format!("{prompt_clean}{task_ctx}") }),
    ];

    let max_steps = req.max_steps.unwrap_or(10).clamp(1, 20);
    let mut use_tools = true;
    let mut used_tools_ever = false;
    let mut steps = Vec::new();
    let mut final_answer = String::new();

    for step_idx in 1..=max_steps {
        let mut payload = json!({
            "model": provider.model.trim(),
            "messages": messages,
            "temperature": 0.2
        });
        if use_tools {
            payload["tools"] = agent_tool_definitions(req.allow_write, req.allow_shell);
        }

        let (code, body) = curl_post_json(
            &endpoint,
            &provider.api_key,
            &payload,
            px.local_url.as_deref(),
            90,
        )?;

        if code >= 400 || code == 0 {
            if use_tools && code == 400 {
                // Fallback automatically if promo API endpoint rejects OpenAI tools schema
                use_tools = false;
                steps.push(AgentStepTrace {
                    step: step_idx,
                    kind: "thought".to_string(),
                    tool_name: None,
                    detail: "Модель не поддерживает function calling — переключено в текстовый режим".to_string(),
                });
                let plain_payload = json!({
                    "model": provider.model.trim(),
                    "messages": messages,
                    "temperature": 0.2
                });
                let (c2, b2) = curl_post_json(
                    &endpoint,
                    &provider.api_key,
                    &plain_payload,
                    px.local_url.as_deref(),
                    90,
                )?;
                if c2 >= 400 || c2 == 0 {
                    let prev: String = b2.chars().take(240).collect();
                    return Err(CoreError::Config(format!("API вернул HTTP {c2}: {prev}")));
                }
                let parsed2: Value = serde_json::from_str(&b2)?;
                final_answer = parsed2["choices"][0]["message"]["content"]
                    .as_str()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                steps.push(AgentStepTrace {
                    step: step_idx,
                    kind: "final".to_string(),
                    tool_name: None,
                    detail: "Получен ответ без tools".to_string(),
                });
                break;
            }
            let prev: String = body.chars().take(280).collect();
            return Err(CoreError::Config(format!("API вернул HTTP {code}: {prev}")));
        }

        let parsed: Value = serde_json::from_str(&body).map_err(|e| {
            let prev: String = body.chars().take(220).collect();
            CoreError::Config(format!("Ошибка ответа JSON ({e}): {prev}"))
        })?;
        let msg = parsed["choices"][0]["message"].clone();
        let content_txt = msg["content"].as_str().unwrap_or("").trim().to_string();
        let tool_calls = msg["tool_calls"].as_array().cloned().unwrap_or_default();

        if tool_calls.is_empty() {
            final_answer = content_txt;
            steps.push(AgentStepTrace {
                step: step_idx,
                kind: "final".to_string(),
                tool_name: None,
                detail: "Агент завершил выполнение".to_string(),
            });
            break;
        }

        used_tools_ever = true;
        messages.push(msg);

        for tc in tool_calls {
            let call_id = tc["id"].as_str().unwrap_or("call_1");
            let fn_name = tc["function"]["name"].as_str().unwrap_or("");
            let raw_args = tc["function"]["arguments"].as_str().unwrap_or("{}");
            let args_val: Value = serde_json::from_str(raw_args).unwrap_or_else(|_| json!({}));

            let (tool_out, summary) = execute_agent_tool(
                fn_name,
                &args_val,
                &workspace,
                req.allow_write,
                req.allow_shell,
                actor,
            );
            steps.push(AgentStepTrace {
                step: step_idx,
                kind: "tool".to_string(),
                tool_name: Some(fn_name.to_string()),
                detail: summary,
            });
            messages.push(json!({
                "role": "tool",
                "tool_call_id": call_id,
                "content": tool_out
            }));
        }
    }

    if final_answer.is_empty() {
        final_answer = "Агент достиг лимита шагов (см. журнал выполненных инструментов).".to_string();
    }

    if let Some(tid) = req.task_id {
        let short_sum: String = final_answer.chars().take(160).collect();
        if req.allow_write {
            let _ = set_agent_task_stage(tid, "review", Some(&short_sum));
        } else {
            let _ = complete_agent_task(tid, Some(actor), &short_sum);
        }
    }

    Ok(ApiAgentRunResult {
        provider_name: provider.name.clone(),
        model: provider.model.clone(),
        final_answer,
        steps_taken: steps.len(),
        latency_ms: started.elapsed().as_millis() as u64,
        used_tools: used_tools_ever,
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endpoint_normalization_handles_variants() {
        assert_eq!(
            chat_completions_endpoint("https://api.deepseek.com/v1"),
            "https://api.deepseek.com/v1/chat/completions"
        );
        assert_eq!(
            chat_completions_endpoint("https://openrouter.ai/api/v1/"),
            "https://openrouter.ai/api/v1/chat/completions"
        );
        assert_eq!(
            chat_completions_endpoint("https://generativelanguage.googleapis.com/v1beta/openai"),
            "https://generativelanguage.googleapis.com/v1beta/openai/chat/completions"
        );
        assert_eq!(
            chat_completions_endpoint("https://custom.example.com/api"),
            "https://custom.example.com/api/v1/chat/completions"
        );
    }

    #[test]
    fn sandbox_rejects_parent_traversal_and_allows_edits() {
        let base = env::temp_dir().join(format!("antipod_agent_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("mkdir");

        assert!(resolve_safe_path(&base, "../outside.txt").is_err());

        let (out_w, _) = execute_agent_tool(
            "write_file",
            &json!({ "path": "hello.txt", "content": "alpha\nbeta\n" }),
            &base,
            true,
            false,
            "test",
        );
        assert!(out_w.contains("Wrote"));

        let (out_e, _) = execute_agent_tool(
            "edit_file",
            &json!({ "path": "hello.txt", "target": "beta", "replacement": "gamma" }),
            &base,
            true,
            false,
            "test",
        );
        assert!(out_e.contains("Edited"));
        let raw = fs::read_to_string(base.join("hello.txt")).expect("read");
        assert_eq!(raw, "alpha\ngamma\n");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn parses_custom_models_providers_json() {
        let sample = r#"[
            {"name":"DeepSeek Free","baseUrl":"https://api.deepseek.com/v1","apiKey":"sk-123456","model":"deepseek-chat"},
            {"label":"Groq","url":"https://api.groq.com/openai/v1","key":"gsk-abc","models":[{"id":"llama-3.3-70b-versatile"}]}
        ]"#;
        let parsed = parse_custom_models_json(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].model, "deepseek-chat");
        assert_eq!(parsed[1].model, "llama-3.3-70b-versatile");
    }
}
