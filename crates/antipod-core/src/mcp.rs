use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

use serde_json::{json, Map, Value};

use crate::config::EngineKind;
use crate::memory::{
    claim_agent_task, complete_agent_task, create_agent_task, delete_memory, list_agent_tasks,
    list_memories, save_memory, search_chats, search_memories,
};
use crate::CoreError;

fn write_mcp_memory_file(cfg_path: &Path, server_exe: Option<&Path>) -> Result<(), CoreError> {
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
    if !obj.get("mcpServers").is_some_and(Value::is_object) {
        obj.insert("mcpServers".to_string(), Value::Object(Map::new()));
    }

    if let Some(servers) = obj.get_mut("mcpServers").and_then(Value::as_object_mut) {
        if let Some(exe) = server_exe {
            let cleaned = exe
                .to_string_lossy()
                .trim_start_matches(r"\\?\")
                .to_string();
            servers.insert(
                "antipod-memory".to_string(),
                json!({
                    "command": cleaned,
                    "args": ["--mcp-memory"]
                }),
            );
        } else {
            servers.remove("antipod-memory");
        }
    }

    let formatted = serde_json::to_string_pretty(&root)?;
    fs::write(cfg_path, formatted)?;
    Ok(())
}

pub fn sync_mcp_memory_config(
    profile_home: &Path,
    server_exe: Option<&Path>,
) -> Result<(), CoreError> {
    let legacy_path = profile_home
        .join(".gemini")
        .join("antigravity")
        .join("mcp_config.json");
    let config_path = profile_home
        .join(".gemini")
        .join("config")
        .join("mcp_config.json");
    write_mcp_memory_file(&legacy_path, server_exe)?;
    write_mcp_memory_file(&config_path, server_exe)?;
    Ok(())
}

pub fn sync_external_engine_mcp(
    profile_home: &Path,
    engine: EngineKind,
    server_exe: Option<&Path>,
) -> Result<(), CoreError> {
    match engine {
        EngineKind::Antigravity => sync_mcp_memory_config(profile_home, server_exe),
        EngineKind::ClaudeCode => {
            write_mcp_memory_file(&profile_home.join(".claude.json"), server_exe)
        }
        EngineKind::Cursor => {
            write_mcp_memory_file(&profile_home.join(".cursor").join("mcp.json"), server_exe)
        }
        EngineKind::Opencode => {
            let cfg_path = profile_home
                .join(".config")
                .join("opencode")
                .join("opencode.json");
            if let Some(parent) = cfg_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut root: Value = if cfg_path.exists() {
                let raw = fs::read_to_string(&cfg_path)?;
                serde_json::from_str(&raw).unwrap_or_else(|_| Value::Object(Map::new()))
            } else {
                Value::Object(Map::new())
            };
            if !root.is_object() {
                root = Value::Object(Map::new());
            }
            let obj = root.as_object_mut().expect("object");
            if !obj.get("mcp").is_some_and(Value::is_object) {
                obj.insert("mcp".to_string(), Value::Object(Map::new()));
            }
            if let Some(mcp_map) = obj.get_mut("mcp").and_then(Value::as_object_mut) {
                if let Some(exe) = server_exe {
                    let cleaned = exe
                        .to_string_lossy()
                        .trim_start_matches(r"\\?\")
                        .to_string();
                    mcp_map.insert(
                        "antipod-memory".to_string(),
                        json!({
                            "type": "local",
                            "command": [cleaned, "--mcp-memory"],
                            "enabled": true
                        }),
                    );
                } else {
                    mcp_map.remove("antipod-memory");
                }
            }
            fs::write(cfg_path, serde_json::to_string_pretty(&root)?)?;
            Ok(())
        }
        EngineKind::Codex => {
            let cfg_path = profile_home.join(".codex").join("config.toml");
            if let Some(parent) = cfg_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut raw = if cfg_path.exists() {
                fs::read_to_string(&cfg_path)?
            } else {
                String::new()
            };
            if !raw.contains("[mcp_servers.antipod-memory]") {
                if let Some(exe) = server_exe {
                    let cleaned = exe
                        .to_string_lossy()
                        .trim_start_matches(r"\\?\")
                        .replace('\\', "\\\\");
                    if !raw.is_empty() && !raw.ends_with('\n') {
                        raw.push('\n');
                    }
                    raw.push_str(&format!(
                        "\n[mcp_servers.antipod-memory]\ncommand = \"{cleaned}\"\nargs = [\"--mcp-memory\"]\n"
                    ));
                    fs::write(cfg_path, raw)?;
                }
            }
            Ok(())
        }
        EngineKind::CustomCli => sync_mcp_memory_config(profile_home, server_exe),
    }
}

pub fn run_mcp_memory_server() -> Result<(), CoreError> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line_res in stdin.lock().lines() {
        let line = match line_res {
            Ok(l) => l,
            Err(_) => break,
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };

        let id = req.get("id").cloned();
        let method = req.get("method").and_then(Value::as_str).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or(Value::Null);

        let Some(req_id) = id else {
            // JSON-RPC notification (e.g. notifications/initialized) — no reply expected
            continue;
        };

        let resp = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "antipod-memory",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "ping" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {}
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "tools": tool_definitions()
                }
            }),
            "tools/call" => {
                let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(Value::Null);
                let result = handle_tool_call(tool_name, &args);
                json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "result": result
                })
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "error": {
                    "code": -32601,
                    "message": format!("Method not found: {method}")
                }
            }),
        };

        let serialized = serde_json::to_string(&resp)?;
        writeln!(out, "{serialized}")?;
        out.flush()?;
    }

    Ok(())
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "memory_search",
            "description": "Search shared AntiPod memory cards and indexed chat artifacts across all isolated Antigravity profiles.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Search keywords" },
                    "scope": { "type": "string", "description": "Optional scope filter (e.g. global or profile/project name)" },
                    "limit": { "type": "integer", "description": "Max results (default 10)" }
                },
                "required": ["query"]
            }
        },
        {
            "name": "memory_save",
            "description": "Save an important decision, architectural rule, or project note into AntiPod shared SQLite memory so all accounts can access it.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string", "description": "Short title" },
                    "content": { "type": "string", "description": "Detailed rule or decision" },
                    "scope": { "type": "string", "description": "Scope: 'global' (default) or project/profile name" },
                    "tags": { "type": "string", "description": "Comma-separated tags" }
                },
                "required": ["title", "content"]
            }
        },
        {
            "name": "memory_list",
            "description": "List recent memory cards saved in AntiPod shared memory.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "limit": { "type": "integer", "description": "Max cards (default 20)" }
                }
            }
        },
        {
            "name": "memory_delete",
            "description": "Delete a memory card by numeric ID.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "integer", "description": "Card ID" }
                },
                "required": ["id"]
            }
        },
        {
            "name": "task_create",
            "description": "Create a shared task in the AntiPod team queue so parallel agents/engines can pick it up without duplicating work.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string", "description": "Short task title" },
                    "description": { "type": "string", "description": "Acceptance criteria, target files, and context" },
                    "scope": { "type": "string", "description": "Project scope name or 'global'" },
                    "branch_name": { "type": "string", "description": "Optional target git branch" }
                },
                "required": ["title"]
            }
        },
        {
            "name": "task_list",
            "description": "List tasks in the AntiPod shared team queue, optionally filtered by scope or status ('open', 'claimed', 'done').",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "scope": { "type": "string" },
                    "status": { "type": "string" },
                    "limit": { "type": "integer" }
                }
            }
        },
        {
            "name": "task_claim",
            "description": "Atomically claim an 'open' task so other agents do not work on the same task simultaneously.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "integer", "description": "Task numeric ID" },
                    "assignee": { "type": "string", "description": "Profile or agent name (defaults to ANTIPOD_PROFILE)" },
                    "branch_name": { "type": "string", "description": "Git branch or worktree used for this task" }
                },
                "required": ["id"]
            }
        },
        {
            "name": "task_done",
            "description": "Mark a task as 'done' and record a concise result summary for teammates or handoff.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": { "type": "integer", "description": "Task numeric ID" },
                    "result_summary": { "type": "string", "description": "Summary of changes, tests run, or output" },
                    "assignee": { "type": "string", "description": "Optional completer name" }
                },
                "required": ["id", "result_summary"]
            }
        }
    ])
}

fn handle_tool_call(name: &str, args: &Value) -> Value {
    let profile_env = env::var("ANTIPOD_PROFILE").unwrap_or_else(|_| "unknown".to_string());
    match execute_tool(name, args, &profile_env) {
        Ok(text) => json!({
            "content": [{ "type": "text", "text": text }]
        }),
        Err(err) => json!({
            "isError": true,
            "content": [{ "type": "text", "text": err.to_string() }]
        }),
    }
}

fn execute_tool(name: &str, args: &Value, profile_env: &str) -> Result<String, CoreError> {
    match name {
        "memory_search" => {
            let query = args.get("query").and_then(Value::as_str).unwrap_or("");
            let scope = args.get("scope").and_then(Value::as_str);
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .map(|n| n as usize)
                .unwrap_or(10);

            let mem_hits = search_memories(query, scope, limit)?;
            let chat_hits = search_chats(query, limit)?;
            Ok(serde_json::to_string_pretty(&json!({
                "memories": mem_hits,
                "chat_artifacts": chat_hits
            }))?)
        }
        "memory_save" => {
            let title = args.get("title").and_then(Value::as_str).unwrap_or("");
            let content = args.get("content").and_then(Value::as_str).unwrap_or("");
            let scope = args.get("scope").and_then(Value::as_str).unwrap_or("global");
            let tags = args.get("tags").and_then(Value::as_str).unwrap_or("");
            let id = save_memory(scope, title, content, tags, profile_env)?;
            Ok(format!(
                "Saved memory card #{id} (scope={scope}, source={profile_env})"
            ))
        }
        "memory_list" => {
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .map(|n| n as usize)
                .unwrap_or(20);
            let cards = list_memories(limit)?;
            Ok(serde_json::to_string_pretty(&cards)?)
        }
        "memory_delete" => {
            let id = args
                .get("id")
                .and_then(Value::as_i64)
                .ok_or_else(|| CoreError::Config("Missing integer 'id'".to_string()))?;
            delete_memory(id)?;
            Ok(format!("Deleted memory card #{id}"))
        }
        "task_create" => {
            let title = args.get("title").and_then(Value::as_str).unwrap_or("");
            let description = args.get("description").and_then(Value::as_str).unwrap_or("");
            let scope = args.get("scope").and_then(Value::as_str).unwrap_or("global");
            let branch = args.get("branch_name").and_then(Value::as_str).unwrap_or("");
            let t = create_agent_task(scope, title, description, branch)?;
            Ok(serde_json::to_string_pretty(&t)?)
        }
        "task_list" => {
            let scope = args.get("scope").and_then(Value::as_str);
            let status = args.get("status").and_then(Value::as_str);
            let limit = args
                .get("limit")
                .and_then(Value::as_u64)
                .map(|n| n as usize)
                .unwrap_or(30);
            let list = list_agent_tasks(scope, status, limit)?;
            Ok(serde_json::to_string_pretty(&list)?)
        }
        "task_claim" => {
            let id = args
                .get("id")
                .and_then(Value::as_i64)
                .ok_or_else(|| CoreError::Config("Missing integer 'id'".to_string()))?;
            let assignee = args
                .get("assignee")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(profile_env);
            let branch = args.get("branch_name").and_then(Value::as_str);
            claim_agent_task(id, assignee, branch)?;
            Ok(format!("Claimed task #{id} by {assignee}"))
        }
        "task_done" => {
            let id = args
                .get("id")
                .and_then(Value::as_i64)
                .ok_or_else(|| CoreError::Config("Missing integer 'id'".to_string()))?;
            let summary = args
                .get("result_summary")
                .and_then(Value::as_str)
                .unwrap_or("");
            let assignee = args
                .get("assignee")
                .and_then(Value::as_str)
                .or(Some(profile_env));
            complete_agent_task(id, assignee, summary)?;
            Ok(format!("Completed task #{id}"))
        }
        _ => Err(CoreError::Config(format!("Unknown tool: {name}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syncs_mcp_memory_without_clobbering_other_servers() {
        let dir = env::temp_dir().join(format!("antipod_mcp_cfg_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let agy = dir.join(".gemini").join("antigravity");
        fs::create_dir_all(&agy).expect("mkdir");
        fs::write(
            agy.join("mcp_config.json"),
            r#"{"mcpServers":{"supabase_mcp":{"command":"npx"}}}"#,
        )
        .expect("write");

        let exe = Path::new(r"C:\AntiPod\AntiPod.exe");
        sync_mcp_memory_config(&dir, Some(exe)).expect("add mcp");
        let raw = fs::read_to_string(agy.join("mcp_config.json")).expect("read");
        assert!(raw.contains("supabase_mcp"));
        assert!(raw.contains("antipod-memory"));
        assert!(raw.contains("--mcp-memory"));

        sync_mcp_memory_config(&dir, None).expect("remove mcp");
        let raw2 = fs::read_to_string(agy.join("mcp_config.json")).expect("read2");
        assert!(raw2.contains("supabase_mcp"));
        assert!(!raw2.contains("antipod-memory"));

        let _ = fs::remove_dir_all(&dir);
    }
}
