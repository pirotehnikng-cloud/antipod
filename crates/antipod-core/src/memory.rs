use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection};
use serde::Serialize;

use crate::config::app_data_dir;
use crate::CoreError;

const MEMORY_DB_FILE: &str = "antipod_memory.db";

#[derive(Debug, Clone, Serialize)]
pub struct IndexStats {
    pub profiles_scanned: usize,
    pub documents_indexed: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct ChatSearchHit {
    pub profile_name: String,
    pub conversation_id: String,
    pub title: String,
    pub snippet: String,
    pub file_path: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryCard {
    pub id: i64,
    pub scope: String,
    pub title: String,
    pub content: String,
    pub tags: String,
    pub source_profile: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentTask {
    pub id: i64,
    pub scope: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub assigned_to: String,
    pub branch_name: String,
    pub result_summary: String,
    pub role_tag: String,
    pub claimed_files: String,
    pub pipeline_next: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProjectBrief {
    pub scope: String,
    pub goal: String,
    pub rules: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TeamEvent {
    pub id: i64,
    pub actor: String,
    pub action: String,
    pub details: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileLockInfo {
    pub task_id: i64,
    pub task_title: String,
    pub assigned_to: String,
    pub branch_name: String,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConversationSummary {
    pub conversation_id: String,
    pub title: String,
    pub updated_at: i64,
    pub has_transcript: bool,
    pub artifact_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct HandoffBundle {
    pub profile_name: String,
    pub conversation_id: Option<String>,
    pub prompt: String,
    pub source_files: usize,
    pub transcript_messages: usize,
    pub memory_cards_used: usize,
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn memory_db_path() -> Result<PathBuf, CoreError> {
    Ok(app_data_dir()?.join(MEMORY_DB_FILE))
}

fn open_db_at(path: &Path) -> Result<Connection, CoreError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(path)
        .map_err(|e| CoreError::Config(format!("Ошибка открытия SQLite {}: {e}", path.display())))?;
    conn.busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|e| CoreError::Config(format!("Ошибка SQLite busy_timeout: {e}")))?;

    conn.execute_batch(
        r#"
        PRAGMA journal_mode = WAL;
        CREATE VIRTUAL TABLE IF NOT EXISTS chat_fts USING fts5(
            profile_name,
            conversation_id,
            title,
            body,
            file_path UNINDEXED,
            updated_at UNINDEXED
        );
        CREATE TABLE IF NOT EXISTS memories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            scope TEXT NOT NULL,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            tags TEXT NOT NULL DEFAULT '',
            source_profile TEXT NOT NULL DEFAULT '',
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );
        CREATE VIRTUAL TABLE IF NOT EXISTS memories_fts USING fts5(
            title,
            content,
            tags,
            scope UNINDEXED,
            source_profile UNINDEXED,
            content='memories',
            content_rowid='id'
        );
        CREATE TRIGGER IF NOT EXISTS memories_ai AFTER INSERT ON memories BEGIN
            INSERT INTO memories_fts(rowid, title, content, tags, scope, source_profile)
            VALUES (new.id, new.title, new.content, new.tags, new.scope, new.source_profile);
        END;
        CREATE TRIGGER IF NOT EXISTS memories_ad AFTER DELETE ON memories BEGIN
            INSERT INTO memories_fts(memories_fts, rowid, title, content, tags, scope, source_profile)
            VALUES ('delete', old.id, old.title, old.content, old.tags, old.scope, old.source_profile);
        END;
        CREATE TRIGGER IF NOT EXISTS memories_au AFTER UPDATE ON memories BEGIN
            INSERT INTO memories_fts(memories_fts, rowid, title, content, tags, scope, source_profile)
            VALUES ('delete', old.id, old.title, old.content, old.tags, old.scope, old.source_profile);
            INSERT INTO memories_fts(rowid, title, content, tags, scope, source_profile)
            VALUES (new.id, new.title, new.content, new.tags, new.scope, new.source_profile);
        END;
        CREATE TABLE IF NOT EXISTS agent_tasks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            scope TEXT NOT NULL DEFAULT 'global',
            title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            status TEXT NOT NULL DEFAULT 'open',
            assigned_to TEXT NOT NULL DEFAULT '',
            branch_name TEXT NOT NULL DEFAULT '',
            result_summary TEXT NOT NULL DEFAULT '',
            role_tag TEXT NOT NULL DEFAULT 'code',
            claimed_files TEXT NOT NULL DEFAULT '',
            pipeline_next TEXT NOT NULL DEFAULT '',
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS project_briefs (
            scope TEXT PRIMARY KEY,
            goal TEXT NOT NULL DEFAULT '',
            rules TEXT NOT NULL DEFAULT '',
            updated_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS team_events (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            actor TEXT NOT NULL DEFAULT 'system',
            action TEXT NOT NULL,
            details TEXT NOT NULL DEFAULT '',
            created_at INTEGER NOT NULL
        );
        "#,
    )
    .map_err(|e| CoreError::Config(format!("Ошибка инициализации схемы SQLite: {e}")))?;

    let _ = conn.execute(
        "ALTER TABLE agent_tasks ADD COLUMN role_tag TEXT NOT NULL DEFAULT 'code'",
        [],
    );
    let _ = conn.execute(
        "ALTER TABLE agent_tasks ADD COLUMN claimed_files TEXT NOT NULL DEFAULT ''",
        [],
    );
    let _ = conn.execute(
        "ALTER TABLE agent_tasks ADD COLUMN pipeline_next TEXT NOT NULL DEFAULT ''",
        [],
    );

    Ok(conn)
}

fn record_team_event_conn(conn: &Connection, actor: &str, action: &str, details: &str) {
    let ts = now_unix();
    let _ = conn.execute(
        "INSERT INTO team_events (actor, action, details, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            if actor.trim().is_empty() {
                "system"
            } else {
                actor.trim()
            },
            action.trim(),
            details.trim(),
            ts
        ],
    );
}

fn open_db() -> Result<Connection, CoreError> {
    let path = memory_db_path()?;
    open_db_at(&path)
}

fn sanitize_fts_query(raw: &str) -> String {
    let tokens: Vec<String> = raw
        .split_whitespace()
        .filter_map(|w| {
            let cleaned: String = w
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            let trimmed = cleaned.trim_matches('-');
            if trimmed.is_empty() {
                None
            } else {
                Some(format!("\"{trimmed}\"*"))
            }
        })
        .collect();
    tokens.join(" ")
}

fn extract_title_from_md(text: &str, fallback: &str) -> String {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(h) = trimmed.strip_prefix("# ") {
            let t = h.trim();
            if !t.is_empty() {
                return t.chars().take(100).collect();
            }
        }
    }
    fallback.to_string()
}

fn collect_brain_markdown_files(
    brain_dir: &Path,
    profile_name: &str,
    out: &mut Vec<(String, String, String, String, String, i64)>,
) {
    let Ok(convs) = fs::read_dir(brain_dir) else {
        return;
    };
    for conv in convs.flatten() {
        let conv_path = conv.path();
        if !conv_path.is_dir() {
            continue;
        }
        let conv_id = conv.file_name().to_string_lossy().to_string();
        if conv_id.starts_with('.') {
            continue;
        }
        let Ok(entries) = fs::read_dir(&conv_path) else {
            continue;
        };
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext != "md" && ext != "txt" {
                continue;
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.len() > 512 * 1024 {
                continue;
            }
            let Ok(body) = fs::read_to_string(&p) else {
                continue;
            };
            let trimmed = body.trim();
            if trimmed.is_empty() {
                continue;
            }
            let fname = p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("note.md");
            let title = extract_title_from_md(trimmed, fname);
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            out.push((
                profile_name.to_string(),
                conv_id.clone(),
                title,
                trimmed.chars().take(24_000).collect(),
                p.to_string_lossy().to_string(),
                mtime,
            ));
        }
    }
}

pub fn reindex_profile_chats(profiles_root: &Path) -> Result<IndexStats, CoreError> {
    let path = memory_db_path()?;
    reindex_profile_chats_at(profiles_root, &path)
}

pub fn reindex_profile_chats_at(
    profiles_root: &Path,
    db_path: &Path,
) -> Result<IndexStats, CoreError> {
    let mut rows = Vec::new();
    let mut profiles_scanned = 0usize;

    if let Ok(entries) = fs::read_dir(profiles_root) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let profile_name = entry.file_name().to_string_lossy().to_string();
            if profile_name.starts_with('_') {
                continue;
            }
            profiles_scanned += 1;
            let brain_dir = p
                .join("home")
                .join(".gemini")
                .join("antigravity")
                .join("brain");
            if brain_dir.exists() {
                collect_brain_markdown_files(&brain_dir, &profile_name, &mut rows);
            }
        }
    }

    let mut conn = open_db_at(db_path)?;
    let tx = conn
        .transaction()
        .map_err(|e| CoreError::Config(format!("Ошибка транзакции SQLite: {e}")))?;
    tx.execute("DELETE FROM chat_fts", [])
        .map_err(|e| CoreError::Config(format!("Ошибка очистки chat_fts: {e}")))?;

    {
        let mut stmt = tx
            .prepare(
                "INSERT INTO chat_fts (profile_name, conversation_id, title, body, file_path, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )
            .map_err(|e| CoreError::Config(format!("Ошибка prepare chat_fts: {e}")))?;
        for (prof, conv_id, title, body, file_path, updated_at) in &rows {
            stmt.execute(params![prof, conv_id, title, body, file_path, updated_at])
                .map_err(|e| CoreError::Config(format!("Ошибка вставки в chat_fts: {e}")))?;
        }
    }

    tx.commit()
        .map_err(|e| CoreError::Config(format!("Ошибка commit chat_fts: {e}")))?;

    Ok(IndexStats {
        profiles_scanned,
        documents_indexed: rows.len(),
    })
}

pub fn search_chats(query: &str, limit: usize) -> Result<Vec<ChatSearchHit>, CoreError> {
    let path = memory_db_path()?;
    search_chats_at(query, limit, &path)
}

pub fn search_chats_at(
    query: &str,
    limit: usize,
    db_path: &Path,
) -> Result<Vec<ChatSearchHit>, CoreError> {
    let conn = open_db_at(db_path)?;
    let limit_i64 = limit.clamp(1, 100) as i64;
    let fts_q = sanitize_fts_query(query);

    let mut hits = Vec::new();
    if fts_q.is_empty() {
        let mut stmt = conn
            .prepare(
                "SELECT profile_name, conversation_id, title, substr(body, 1, 220), file_path, updated_at FROM chat_fts ORDER BY updated_at DESC LIMIT ?1",
            )
            .map_err(|e| CoreError::Config(format!("Ошибка запроса chat_fts: {e}")))?;
        let rows = stmt
            .query_map(params![limit_i64], |r| {
                Ok(ChatSearchHit {
                    profile_name: r.get(0)?,
                    conversation_id: r.get(1)?,
                    title: r.get(2)?,
                    snippet: r.get::<_, String>(3)?.replace('\n', " "),
                    file_path: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            })
            .map_err(|e| CoreError::Config(format!("Ошибка чтения chat_fts: {e}")))?;
        for row in rows.flatten() {
            hits.push(row);
        }
        return Ok(hits);
    }

    let mut stmt = conn
        .prepare(
            "SELECT profile_name, conversation_id, title, snippet(chat_fts, 3, '[', ']', '...', 24), file_path, updated_at FROM chat_fts WHERE chat_fts MATCH ?1 ORDER BY bm25(chat_fts) LIMIT ?2",
        )
        .map_err(|e| CoreError::Config(format!("Ошибка FTS5 поиска: {e}")))?;
    let rows = stmt
        .query_map(params![fts_q, limit_i64], |r| {
            Ok(ChatSearchHit {
                profile_name: r.get(0)?,
                conversation_id: r.get(1)?,
                title: r.get(2)?,
                snippet: r.get::<_, String>(3)?.replace('\n', " "),
                file_path: r.get(4)?,
                updated_at: r.get(5)?,
            })
        })
        .map_err(|e| CoreError::Config(format!("Ошибка чтения FTS5: {e}")))?;

    for row in rows.flatten() {
        hits.push(row);
    }
    Ok(hits)
}

pub fn save_memory(
    scope: &str,
    title: &str,
    content: &str,
    tags: &str,
    source_profile: &str,
) -> Result<i64, CoreError> {
    let path = memory_db_path()?;
    save_memory_at(scope, title, content, tags, source_profile, &path)
}

pub fn save_memory_at(
    scope: &str,
    title: &str,
    content: &str,
    tags: &str,
    source_profile: &str,
    db_path: &Path,
) -> Result<i64, CoreError> {
    let clean_title = title.trim();
    let clean_content = content.trim();
    if clean_title.is_empty() || clean_content.is_empty() {
        return Err(CoreError::Config(
            "Заголовок и содержимое карточки памяти не могут быть пустыми".to_string(),
        ));
    }
    let clean_scope = {
        let s = scope.trim();
        if s.is_empty() {
            "global"
        } else {
            s
        }
    };
    let ts = now_unix();
    let conn = open_db_at(db_path)?;
    conn.execute(
        "INSERT INTO memories (scope, title, content, tags, source_profile, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            clean_scope,
            clean_title,
            clean_content,
            tags.trim(),
            source_profile.trim(),
            ts,
            ts
        ],
    )
    .map_err(|e| CoreError::Config(format!("Ошибка сохранения памяти: {e}")))?;
    let id = conn.last_insert_rowid();
    record_team_event_conn(
        &conn,
        source_profile,
        "memory_save",
        &format!("#{id} [{clean_scope}] {clean_title}"),
    );
    Ok(id)
}

pub fn list_memories(limit: usize) -> Result<Vec<MemoryCard>, CoreError> {
    let path = memory_db_path()?;
    list_memories_at(limit, &path)
}

pub fn list_memories_at(limit: usize, db_path: &Path) -> Result<Vec<MemoryCard>, CoreError> {
    let conn = open_db_at(db_path)?;
    let limit_i64 = limit.clamp(1, 200) as i64;
    let mut stmt = conn
        .prepare(
            "SELECT id, scope, title, content, tags, source_profile, created_at, updated_at FROM memories ORDER BY updated_at DESC, id DESC LIMIT ?1",
        )
        .map_err(|e| CoreError::Config(format!("Ошибка списка памяти: {e}")))?;
    let rows = stmt
        .query_map(params![limit_i64], |r| {
            Ok(MemoryCard {
                id: r.get(0)?,
                scope: r.get(1)?,
                title: r.get(2)?,
                content: r.get(3)?,
                tags: r.get(4)?,
                source_profile: r.get(5)?,
                created_at: r.get(6)?,
                updated_at: r.get(7)?,
            })
        })
        .map_err(|e| CoreError::Config(format!("Ошибка чтения памяти: {e}")))?;

    Ok(rows.flatten().collect())
}

pub fn search_memories(
    query: &str,
    scope: Option<&str>,
    limit: usize,
) -> Result<Vec<MemoryCard>, CoreError> {
    let path = memory_db_path()?;
    search_memories_at(query, scope, limit, &path)
}

pub fn search_memories_at(
    query: &str,
    scope: Option<&str>,
    limit: usize,
    db_path: &Path,
) -> Result<Vec<MemoryCard>, CoreError> {
    let fts_q = sanitize_fts_query(query);
    if fts_q.is_empty() {
        let all = list_memories_at(limit, db_path)?;
        return Ok(match scope.map(str::trim).filter(|s| !s.is_empty()) {
            Some(sc) => all.into_iter().filter(|m| m.scope == sc || m.scope == "global").collect(),
            None => all,
        });
    }

    let conn = open_db_at(db_path)?;
    let limit_i64 = limit.clamp(1, 100) as i64;
    let scope_filter = scope.map(str::trim).filter(|s| !s.is_empty());

    let mut out = Vec::new();
    let mut stmt = conn
        .prepare(
            "SELECT m.id, m.scope, m.title, m.content, m.tags, m.source_profile, m.created_at, m.updated_at \
             FROM memories_fts f JOIN memories m ON m.id = f.rowid \
             WHERE memories_fts MATCH ?1 ORDER BY bm25(memories_fts) LIMIT ?2",
        )
        .map_err(|e| CoreError::Config(format!("Ошибка поиска в памяти: {e}")))?;
    let rows = stmt
        .query_map(params![fts_q, limit_i64], |r| {
            Ok(MemoryCard {
                id: r.get(0)?,
                scope: r.get(1)?,
                title: r.get(2)?,
                content: r.get(3)?,
                tags: r.get(4)?,
                source_profile: r.get(5)?,
                created_at: r.get(6)?,
                updated_at: r.get(7)?,
            })
        })
        .map_err(|e| CoreError::Config(format!("Ошибка чтения поиска памяти: {e}")))?;

    for card in rows.flatten() {
        if let Some(sc) = scope_filter {
            if card.scope != sc && card.scope != "global" {
                continue;
            }
        }
        out.push(card);
    }
    Ok(out)
}

pub fn delete_memory(id: i64) -> Result<(), CoreError> {
    let conn = open_db()?;
    conn.execute("DELETE FROM memories WHERE id = ?1", params![id])
        .map_err(|e| CoreError::Config(format!("Ошибка удаления карточки памяти: {e}")))?;
    Ok(())
}

pub fn create_agent_task(
    scope: &str,
    title: &str,
    description: &str,
    branch_name: &str,
    role_tag: Option<&str>,
    claimed_files: Option<&str>,
    pipeline_next: Option<&str>,
) -> Result<AgentTask, CoreError> {
    let path = memory_db_path()?;
    create_agent_task_at(
        scope,
        title,
        description,
        branch_name,
        role_tag,
        claimed_files,
        pipeline_next,
        &path,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn create_agent_task_at(
    scope: &str,
    title: &str,
    description: &str,
    branch_name: &str,
    role_tag: Option<&str>,
    claimed_files: Option<&str>,
    pipeline_next: Option<&str>,
    db_path: &Path,
) -> Result<AgentTask, CoreError> {
    let clean_title = title.trim();
    if clean_title.is_empty() {
        return Err(CoreError::Config("Название задачи не может быть пустым".to_string()));
    }
    let clean_scope = if scope.trim().is_empty() {
        "global"
    } else {
        scope.trim()
    };
    let clean_desc = description.trim();
    let clean_branch = branch_name.trim();
    let clean_role = role_tag
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("code");
    let clean_files = claimed_files.map(str::trim).unwrap_or("");
    let clean_next = pipeline_next.map(str::trim).unwrap_or("");
    let now = now_unix();
    let conn = open_db_at(db_path)?;
    conn.execute(
        "INSERT INTO agent_tasks (scope, title, description, status, assigned_to, branch_name, result_summary, role_tag, claimed_files, pipeline_next, created_at, updated_at) \
         VALUES (?1, ?2, ?3, 'open', '', ?4, '', ?5, ?6, ?7, ?8, ?9)",
        params![
            clean_scope,
            clean_title,
            clean_desc,
            clean_branch,
            clean_role,
            clean_files,
            clean_next,
            now,
            now
        ],
    )
    .map_err(|e| CoreError::Config(format!("Ошибка создания задачи: {e}")))?;
    let id = conn.last_insert_rowid();
    record_team_event_conn(
        &conn,
        "команда",
        "task_create",
        &format!("#{id} [{clean_role}] {clean_title}"),
    );
    Ok(AgentTask {
        id,
        scope: clean_scope.to_string(),
        title: clean_title.to_string(),
        description: clean_desc.to_string(),
        status: "open".to_string(),
        assigned_to: String::new(),
        branch_name: clean_branch.to_string(),
        result_summary: String::new(),
        role_tag: clean_role.to_string(),
        claimed_files: clean_files.to_string(),
        pipeline_next: clean_next.to_string(),
        created_at: now,
        updated_at: now,
    })
}

pub fn list_agent_tasks(
    scope: Option<&str>,
    status: Option<&str>,
    limit: usize,
) -> Result<Vec<AgentTask>, CoreError> {
    let path = memory_db_path()?;
    list_agent_tasks_at(scope, status, limit, &path)
}

pub fn list_agent_tasks_at(
    scope: Option<&str>,
    status: Option<&str>,
    limit: usize,
    db_path: &Path,
) -> Result<Vec<AgentTask>, CoreError> {
    let conn = open_db_at(db_path)?;
    let limit_i64 = limit.clamp(1, 200) as i64;
    let mut stmt = conn
        .prepare(
            "SELECT id, scope, title, description, status, assigned_to, branch_name, result_summary, role_tag, claimed_files, pipeline_next, created_at, updated_at \
             FROM agent_tasks ORDER BY CASE status WHEN 'claimed' THEN 0 WHEN 'review' THEN 1 WHEN 'open' THEN 2 ELSE 3 END, updated_at DESC, id DESC LIMIT ?1",
        )
        .map_err(|e| CoreError::Config(format!("Ошибка списка задач: {e}")))?;
    let rows = stmt
        .query_map(params![limit_i64], |r| {
            Ok(AgentTask {
                id: r.get(0)?,
                scope: r.get(1)?,
                title: r.get(2)?,
                description: r.get(3)?,
                status: r.get(4)?,
                assigned_to: r.get(5)?,
                branch_name: r.get(6)?,
                result_summary: r.get(7)?,
                role_tag: r.get(8)?,
                claimed_files: r.get(9)?,
                pipeline_next: r.get(10)?,
                created_at: r.get(11)?,
                updated_at: r.get(12)?,
            })
        })
        .map_err(|e| CoreError::Config(format!("Ошибка чтения задач: {e}")))?;

    let scope_f = scope.map(str::trim).filter(|s| !s.is_empty());
    let status_f = status.map(str::trim).filter(|s| !s.is_empty());
    let mut out = Vec::new();
    for t in rows.flatten() {
        if let Some(sc) = scope_f {
            if t.scope != sc && t.scope != "global" {
                continue;
            }
        }
        if let Some(st) = status_f {
            if t.status != st {
                continue;
            }
        }
        out.push(t);
    }
    Ok(out)
}

pub fn claim_agent_task(
    id: i64,
    assignee: &str,
    branch_name: Option<&str>,
    claimed_files: Option<&str>,
) -> Result<(), CoreError> {
    let path = memory_db_path()?;
    claim_agent_task_at(id, assignee, branch_name, claimed_files, &path)
}

pub fn claim_agent_task_at(
    id: i64,
    assignee: &str,
    branch_name: Option<&str>,
    claimed_files: Option<&str>,
    db_path: &Path,
) -> Result<(), CoreError> {
    let who = if assignee.trim().is_empty() {
        "agent"
    } else {
        assignee.trim()
    };
    let branch = branch_name.map(str::trim).unwrap_or("");
    let files = claimed_files.map(str::trim).unwrap_or("");
    let now = now_unix();
    let conn = open_db_at(db_path)?;
    let changed = conn
        .execute(
            "UPDATE agent_tasks SET status = 'claimed', assigned_to = ?1, \
             branch_name = CASE WHEN ?2 != '' THEN ?2 ELSE branch_name END, \
             claimed_files = CASE WHEN ?3 != '' THEN ?3 ELSE claimed_files END, \
             updated_at = ?4 WHERE id = ?5 AND status = 'open'",
            params![who, branch, files, now, id],
        )
        .map_err(|e| CoreError::Config(format!("Ошибка взятия задачи: {e}")))?;
    if changed == 0 {
        let current: Option<(String, String)> = conn
            .query_row(
                "SELECT status, assigned_to FROM agent_tasks WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();
        return match current {
            None => Err(CoreError::Config(format!("Задача #{id} не найдена"))),
            Some((st, owner)) => Err(CoreError::Config(format!(
                "Задача #{id} недоступна (status={st}, assigned_to={owner})"
            ))),
        };
    }
    record_team_event_conn(
        &conn,
        who,
        "task_claim",
        &format!(
            "Взята задача #{id}{}",
            if branch.is_empty() {
                String::new()
            } else {
                format!(" ({branch})")
            }
        ),
    );
    Ok(())
}

pub fn set_agent_task_stage(id: i64, status: &str, note: Option<&str>) -> Result<(), CoreError> {
    let path = memory_db_path()?;
    set_agent_task_stage_at(id, status, note, &path)
}

pub fn set_agent_task_stage_at(
    id: i64,
    status: &str,
    note: Option<&str>,
    db_path: &Path,
) -> Result<(), CoreError> {
    let clean = match status.trim() {
        "open" | "claimed" | "review" | "done" => status.trim(),
        other => {
            return Err(CoreError::Config(format!(
                "Неизвестный статус задачи: '{other}'"
            )));
        }
    };
    let clean_note = note.map(str::trim).unwrap_or("");
    let now = now_unix();
    let conn = open_db_at(db_path)?;
    let changed = conn
        .execute(
            "UPDATE agent_tasks SET status = ?1, \
             result_summary = CASE WHEN ?2 != '' THEN ?2 ELSE result_summary END, \
             updated_at = ?3 WHERE id = ?4",
            params![clean, clean_note, now, id],
        )
        .map_err(|e| CoreError::Config(format!("Ошибка обновления стадии задачи: {e}")))?;
    if changed == 0 {
        return Err(CoreError::Config(format!("Задача #{id} не найдена")));
    }
    record_team_event_conn(
        &conn,
        "команда",
        &format!("task_{clean}"),
        &format!("Задача #{id} → {clean}"),
    );
    Ok(())
}

pub fn complete_agent_task(
    id: i64,
    assignee: Option<&str>,
    result_summary: &str,
) -> Result<(), CoreError> {
    let path = memory_db_path()?;
    complete_agent_task_at(id, assignee, result_summary, &path)
}

pub fn complete_agent_task_at(
    id: i64,
    assignee: Option<&str>,
    result_summary: &str,
    db_path: &Path,
) -> Result<(), CoreError> {
    let who = assignee.map(str::trim).unwrap_or("");
    let now = now_unix();
    let conn = open_db_at(db_path)?;
    let changed = conn
        .execute(
            "UPDATE agent_tasks SET status = 'done', result_summary = ?1, \
             assigned_to = CASE WHEN assigned_to = '' AND ?2 != '' THEN ?2 ELSE assigned_to END, \
             updated_at = ?3 WHERE id = ?4",
            params![result_summary.trim(), who, now, id],
        )
        .map_err(|e| CoreError::Config(format!("Ошибка завершения задачи: {e}")))?;
    if changed == 0 {
        return Err(CoreError::Config(format!("Задача #{id} не найдена")));
    }
    record_team_event_conn(
        &conn,
        if who.is_empty() { "команда" } else { who },
        "task_done",
        &format!("Задача #{id} завершена: {}", result_summary.trim()),
    );
    Ok(())
}

pub fn delete_agent_task(id: i64) -> Result<(), CoreError> {
    let conn = open_db()?;
    conn.execute("DELETE FROM agent_tasks WHERE id = ?1", params![id])
        .map_err(|e| CoreError::Config(format!("Ошибка удаления задачи: {e}")))?;
    Ok(())
}

pub fn save_project_brief(scope: &str, goal: &str, rules: &str) -> Result<ProjectBrief, CoreError> {
    let path = memory_db_path()?;
    save_project_brief_at(scope, goal, rules, &path)
}

pub fn save_project_brief_at(
    scope: &str,
    goal: &str,
    rules: &str,
    db_path: &Path,
) -> Result<ProjectBrief, CoreError> {
    let clean_scope = if scope.trim().is_empty() {
        "global"
    } else {
        scope.trim()
    };
    let clean_goal = goal.trim();
    let clean_rules = rules.trim();
    let now = now_unix();
    let conn = open_db_at(db_path)?;
    conn.execute(
        "INSERT INTO project_briefs (scope, goal, rules, updated_at) VALUES (?1, ?2, ?3, ?4) \
         ON CONFLICT(scope) DO UPDATE SET goal = excluded.goal, rules = excluded.rules, updated_at = excluded.updated_at",
        params![clean_scope, clean_goal, clean_rules, now],
    )
    .map_err(|e| CoreError::Config(format!("Ошибка сохранения брифинга: {e}")))?;
    record_team_event_conn(
        &conn,
        "команда",
        "brief_update",
        &format!("Обновлён брифинг проекта [{clean_scope}]"),
    );
    Ok(ProjectBrief {
        scope: clean_scope.to_string(),
        goal: clean_goal.to_string(),
        rules: clean_rules.to_string(),
        updated_at: now,
    })
}

pub fn get_project_brief(scope: &str) -> Result<Option<ProjectBrief>, CoreError> {
    let path = memory_db_path()?;
    get_project_brief_at(scope, &path)
}

pub fn get_project_brief_at(scope: &str, db_path: &Path) -> Result<Option<ProjectBrief>, CoreError> {
    let clean_scope = if scope.trim().is_empty() {
        "global"
    } else {
        scope.trim()
    };
    let conn = open_db_at(db_path)?;
    let row = conn
        .query_row(
            "SELECT scope, goal, rules, updated_at FROM project_briefs WHERE scope = ?1",
            params![clean_scope],
            |r| {
                Ok(ProjectBrief {
                    scope: r.get(0)?,
                    goal: r.get(1)?,
                    rules: r.get(2)?,
                    updated_at: r.get(3)?,
                })
            },
        )
        .ok();
    Ok(row)
}

pub fn list_team_events(limit: usize) -> Result<Vec<TeamEvent>, CoreError> {
    let path = memory_db_path()?;
    list_team_events_at(limit, &path)
}

pub fn list_team_events_at(limit: usize, db_path: &Path) -> Result<Vec<TeamEvent>, CoreError> {
    let conn = open_db_at(db_path)?;
    let limit_i64 = limit.clamp(1, 200) as i64;
    let mut stmt = conn
        .prepare("SELECT id, actor, action, details, created_at FROM team_events ORDER BY id DESC LIMIT ?1")
        .map_err(|e| CoreError::Config(format!("Ошибка списка событий: {e}")))?;
    let rows = stmt
        .query_map(params![limit_i64], |r| {
            Ok(TeamEvent {
                id: r.get(0)?,
                actor: r.get(1)?,
                action: r.get(2)?,
                details: r.get(3)?,
                created_at: r.get(4)?,
            })
        })
        .map_err(|e| CoreError::Config(format!("Ошибка чтения событий: {e}")))?;
    Ok(rows.flatten().collect())
}

pub fn list_file_locks(scope: Option<&str>) -> Result<Vec<FileLockInfo>, CoreError> {
    let path = memory_db_path()?;
    list_file_locks_at(scope, &path)
}

pub fn list_file_locks_at(
    scope: Option<&str>,
    db_path: &Path,
) -> Result<Vec<FileLockInfo>, CoreError> {
    let tasks = list_agent_tasks_at(scope, None, 200, db_path)?;
    let mut out = Vec::new();
    for t in tasks {
        if t.status != "claimed" && t.status != "review" {
            continue;
        }
        let files: Vec<String> = t
            .claimed_files
            .split([',', ';', '\n'])
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect();
        if files.is_empty() {
            continue;
        }
        out.push(FileLockInfo {
            task_id: t.id,
            task_title: t.title,
            assigned_to: t.assigned_to,
            branch_name: t.branch_name,
            files,
        });
    }
    Ok(out)
}

fn clean_transcript_text(raw: &str) -> String {
    let mut s = raw.trim();
    if let Some(idx) = s.find("<ADDITIONAL_METADATA>") {
        s = s[..idx].trim();
    }
    if let Some(rest) = s.strip_prefix("<USER_REQUEST>") {
        s = rest.trim();
    }
    if let Some(rest) = s.strip_suffix("</USER_REQUEST>") {
        s = rest.trim();
    }
    s.to_string()
}

fn read_transcript_messages(conv_path: &Path) -> Vec<(String, String)> {
    let transcript_path = conv_path
        .join(".system_generated")
        .join("logs")
        .join("transcript.jsonl");
    let Ok(raw) = fs::read_to_string(&transcript_path) else {
        return Vec::new();
    };
    let mut msgs = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
            continue;
        };
        let msg_type = val.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let role = match msg_type {
            "USER_INPUT" => "Пользователь",
            "PLANNER_RESPONSE" => "Ассистент",
            _ => continue,
        };
        let Some(content) = val.get("content").and_then(|v| v.as_str()) else {
            continue;
        };
        let cleaned = clean_transcript_text(content);
        if cleaned.is_empty() {
            continue;
        }
        msgs.push((role.to_string(), cleaned));
    }
    msgs
}

fn extract_conversation_title(conv_path: &Path, fallback_id: &str) -> (String, bool, usize) {
    let mut artifact_count = 0usize;
    let mut md_title = None;

    if let Ok(entries) = fs::read_dir(conv_path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let ext = p
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext == "md" {
                artifact_count += 1;
                if md_title.is_none() {
                    if let Ok(text) = fs::read_to_string(&p) {
                        let fname = entry.file_name().to_string_lossy().to_string();
                        let t = extract_title_from_md(&text, &fname);
                        if !t.is_empty() {
                            md_title = Some(t);
                        }
                    }
                }
            }
        }
    }

    let msgs = read_transcript_messages(conv_path);
    let has_transcript = !msgs.is_empty();
    let transcript_title = msgs
        .iter()
        .find(|(role, _)| role == "Пользователь")
        .map(|(_, text)| {
            let first_line = text.lines().next().unwrap_or(text).trim();
            let shortened: String = first_line.chars().take(72).collect();
            if first_line.chars().count() > 72 {
                format!("{shortened}...")
            } else {
                shortened
            }
        });

    let title = transcript_title
        .or(md_title)
        .unwrap_or_else(|| fallback_id.chars().take(12).collect());
    (title, has_transcript, artifact_count)
}

fn read_annotation_title(antigravity_dir: &Path, conv_id: &str) -> Option<String> {
    let pbtxt_path = antigravity_dir
        .join("annotations")
        .join(format!("{conv_id}.pbtxt"));
    let raw = fs::read_to_string(&pbtxt_path).ok()?;
    let start = raw.find("title:\"")? + "title:\"".len();
    let bytes = raw.as_bytes();
    let mut i = start;
    let mut out = String::new();
    while i < bytes.len() {
        let ch = raw[i..].chars().next()?;
        i += ch.len_utf8();
        if ch == '\\' {
            if let Some(esc) = raw[i..].chars().next() {
                i += esc.len_utf8();
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push(' '),
                    _ => out.push(esc),
                }
            }
        } else if ch == '"' {
            break;
        } else {
            out.push(ch);
        }
    }
    let trimmed = out.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub fn list_profile_conversations(
    profiles_root: &Path,
    profile_name: &str,
) -> Vec<ConversationSummary> {
    let antigravity_dir = profiles_root
        .join(profile_name)
        .join("home")
        .join(".gemini")
        .join("antigravity");
    let brain_dir = antigravity_dir.join("brain");

    let mut convs = Vec::new();
    let Ok(entries) = fs::read_dir(&brain_dir) else {
        return convs;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let conv_id = entry.file_name().to_string_lossy().to_string();
        if conv_id.starts_with('.') {
            continue;
        }
        let updated_at = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let (fallback_title, has_transcript, artifact_count) =
            extract_conversation_title(&p, &conv_id);
        let title =
            read_annotation_title(&antigravity_dir, &conv_id).unwrap_or(fallback_title);
        convs.push(ConversationSummary {
            conversation_id: conv_id,
            title,
            updated_at,
            has_transcript,
            artifact_count,
        });
    }
    convs.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    convs
}

pub fn build_handoff_bundle(
    profiles_root: &Path,
    profile_name: &str,
    conversation_id: Option<&str>,
    format: Option<&str>,
) -> Result<HandoffBundle, CoreError> {
    let brain_dir = profiles_root
        .join(profile_name)
        .join("home")
        .join(".gemini")
        .join("antigravity")
        .join("brain");

    let mut conv_dirs: Vec<(i64, String, PathBuf)> = Vec::new();
    if let Ok(entries) = fs::read_dir(&brain_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_dir() {
                continue;
            }
            let conv_id = entry.file_name().to_string_lossy().to_string();
            if conv_id.starts_with('.') {
                continue;
            }
            let mtime = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            conv_dirs.push((mtime, conv_id, p));
        }
    }
    conv_dirs.sort_by(|a, b| b.0.cmp(&a.0));

    let chosen = if let Some(req_id) = conversation_id.map(str::trim).filter(|s| !s.is_empty()) {
        conv_dirs
            .iter()
            .find(|(_, id, _)| id == req_id)
            .or_else(|| conv_dirs.first())
    } else {
        conv_dirs.first()
    };

    let mut sections = Vec::new();
    let mut latest_conv_id = None;
    let mut source_files = 0usize;
    let mut transcript_messages = 0usize;

    let mut goal_excerpt: Option<String> = None;
    let mut artifact_names: Vec<String> = Vec::new();
    let mut recent_msgs: Vec<(String, String)> = Vec::new();

    if let Some((_, conv_id, conv_path)) = chosen {
        latest_conv_id = Some(conv_id.clone());
        let mut files: Vec<(String, String)> = Vec::new();
        if let Ok(entries) = fs::read_dir(conv_path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_file() {
                    continue;
                }
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                if ext != "md" {
                    continue;
                }
                if let Ok(text) = fs::read_to_string(&p) {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        let fname = entry.file_name().to_string_lossy().to_string();
                        let excerpt: String = trimmed.chars().take(3000).collect();
                        artifact_names.push(fname.clone());
                        files.push((fname, excerpt));
                    }
                }
            }
        }
        files.sort_by(|a, b| a.0.cmp(&b.0));
        source_files = files.len();
        for (fname, excerpt) in files {
            sections.push(format!("### Артефакт `{fname}`\n{excerpt}"));
        }

        let msgs = read_transcript_messages(conv_path);
        transcript_messages = msgs.len();
        if !msgs.is_empty() {
            goal_excerpt = msgs
                .iter()
                .find(|(role, _)| role == "Пользователь")
                .map(|(_, text)| text.chars().take(600).collect());
            let tail_start = msgs.len().saturating_sub(12);
            let mut lines = Vec::new();
            for (role, text) in &msgs[tail_start..] {
                let snippet: String = text.chars().take(900).collect();
                let suffix = if text.chars().count() > 900 { "..." } else { "" };
                recent_msgs.push((role.clone(), format!("{snippet}{suffix}")));
                lines.push(format!("**{role}:** {snippet}{suffix}"));
            }
            sections.push(format!(
                "### Последние сообщения ветки (всего: {transcript_messages})\n{}",
                lines.join("\n\n")
            ));
        }
    }

    let memories = list_memories(10).unwrap_or_default();
    let relevant_memories: Vec<&MemoryCard> = memories
        .iter()
        .filter(|m| m.scope == "global" || m.source_profile == profile_name || m.scope == profile_name)
        .take(6)
        .collect();
    let memory_cards_used = relevant_memories.len();

    if !relevant_memories.is_empty() {
        let mut mem_lines = Vec::new();
        for m in &relevant_memories {
            mem_lines.push(format!("- **[{}] {}**: {}", m.scope, m.title, m.content));
        }
        sections.push(format!("### Закреплённые карточки памяти\n{}", mem_lines.join("\n")));
    }

    let is_neutral = format
        .map(str::trim)
        .is_some_and(|f| f.eq_ignore_ascii_case("neutral"));

    let prompt = if sections.is_empty() {
        format!(
            "Продолжаем работу из профиля `{profile_name}`.\nАктивных артефактов и карточек памяти не найдено — опишите текущую задачу или сохраните карточку памяти через MCP."
        )
    } else if is_neutral {
        let mut parts = Vec::new();
        parts.push(format!(
            "# Нейтральная эстафета задачи (источник: `{profile_name}`)"
        ));
        parts.push(
            "Перенесено для продолжения в другом AI-инструменте (OpenCode / Claude Code / Cursor / Codex / Antigravity)."
                .to_string(),
        );
        if let Some(goal) = goal_excerpt {
            parts.push(format!("## Цель\n{goal}"));
        }
        if !artifact_names.is_empty() {
            parts.push(format!(
                "## Артефакты и файлы контекста\n{}",
                artifact_names
                    .iter()
                    .map(|n| format!("- `{n}`"))
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
        }
        if !recent_msgs.is_empty() {
            let log = recent_msgs
                .iter()
                .map(|(r, t)| format!("- **{r}:** {t}"))
                .collect::<Vec<_>>()
                .join("\n");
            parts.push(format!(
                "## Что уже сделано (последние шаги из {transcript_messages})\n{log}"
            ));
        }
        if !relevant_memories.is_empty() {
            let mems = relevant_memories
                .iter()
                .map(|m| format!("- **[{}] {}**: {}", m.scope, m.title, m.content))
                .collect::<Vec<_>>()
                .join("\n");
            parts.push(format!("## Общие правила (`antipod-memory`)\n{mems}"));
        }
        parts.push(
            "## Следующий шаг\nИзучи контекст выше (и при необходимости проверь `antipod-memory`) и продолжи выполнение задачи."
                .to_string(),
        );
        parts.join("\n\n")
    } else {
        format!(
            "# Эстафета контекста (из профиля `{profile_name}`)\n\nПродолжи работу с места остановки. Ниже контекст выбранной ветки{} и ключевые правила проекта:\n\n{}",
            latest_conv_id
                .as_deref()
                .map(|id| format!(" (`{id}`)"))
                .unwrap_or_default(),
            sections.join("\n\n")
        )
    };

    Ok(HandoffBundle {
        profile_name: profile_name.to_string(),
        conversation_id: latest_conv_id,
        prompt,
        source_files,
        transcript_messages,
        memory_cards_used,
    })
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<usize, CoreError> {
    fs::create_dir_all(dst)?;
    let mut copied = 0usize;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if file_type.is_dir() {
            copied += copy_dir_recursive(&from, &to)?;
        } else if file_type.is_file() {
            fs::copy(&from, &to)?;
            copied += 1;
        }
    }
    Ok(copied)
}

pub fn copy_conversation_to_profile(
    profiles_root: &Path,
    source_profile: &str,
    target_profile: &str,
    conversation_id: &str,
) -> Result<usize, CoreError> {
    let conv_id = conversation_id.trim();
    if conv_id.is_empty() || conv_id.contains("..") || conv_id.contains('/') || conv_id.contains('\\') {
        return Err(CoreError::Config("Некорректный ID ветки".to_string()));
    }
    let src_ag = profiles_root
        .join(source_profile)
        .join("home")
        .join(".gemini")
        .join("antigravity");
    let dst_ag = profiles_root
        .join(target_profile)
        .join("home")
        .join(".gemini")
        .join("antigravity");

    let src_brain = src_ag.join("brain").join(conv_id);
    if !src_brain.is_dir() {
        return Err(CoreError::Config(format!(
            "Ветка `{conv_id}` не найдена в профиле `{source_profile}`"
        )));
    }
    let dst_brain = dst_ag.join("brain").join(conv_id);
    let mut copied = copy_dir_recursive(&src_brain, &dst_brain)?;

    let src_ann = src_ag.join("annotations").join(format!("{conv_id}.pbtxt"));
    if src_ann.is_file() {
        let dst_ann_dir = dst_ag.join("annotations");
        fs::create_dir_all(&dst_ann_dir)?;
        fs::copy(&src_ann, dst_ann_dir.join(format!("{conv_id}.pbtxt")))?;
        copied += 1;
    }

    // Also copy matching row(s) in conversation_summaries.db if present so Antigravity shows the branch in its sidebar
    let src_sum_db = src_ag.join("conversation_summaries.db");
    let dst_sum_db = dst_ag.join("conversation_summaries.db");
    if src_sum_db.is_file() && dst_sum_db.is_file() {
        if let Ok(src_conn) = Connection::open_with_flags(
            &src_sum_db,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        ) {
            if let Ok(dst_conn) = Connection::open(&dst_sum_db) {
                let _ = dst_conn.busy_timeout(std::time::Duration::from_secs(3));
                let tables: Vec<String> = src_conn
                    .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'")
                    .and_then(|mut s| {
                        let rows = s.query_map([], |r| r.get::<_, String>(0))?;
                        Ok(rows.flatten().collect())
                    })
                    .unwrap_or_default();

                for table in tables {
                    let cols: Vec<String> = src_conn
                        .prepare(&format!("PRAGMA table_info(\"{table}\")"))
                        .and_then(|mut s| {
                            let rows = s.query_map([], |r| r.get::<_, String>(1))?;
                            Ok(rows.flatten().collect())
                        })
                        .unwrap_or_default();
                    let id_col = cols
                        .iter()
                        .find(|c| {
                            let l = c.to_ascii_lowercase();
                            l == "conversation_id" || l == "cascade_id" || l == "id"
                        })
                        .cloned();
                    let Some(id_col) = id_col else {
                        continue;
                    };
                    let col_list = cols
                        .iter()
                        .map(|c| format!("\"{c}\""))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let placeholders = (1..=cols.len())
                        .map(|i| format!("?{i}"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    let sel_sql = format!(
                        "SELECT {col_list} FROM \"{table}\" WHERE \"{id_col}\" = ?1"
                    );
                    let ins_sql = format!(
                        "INSERT OR REPLACE INTO \"{table}\" ({col_list}) VALUES ({placeholders})"
                    );
                    if let Ok(mut sel_stmt) = src_conn.prepare(&sel_sql) {
                        if let Ok(mut rows) = sel_stmt.query(params![conv_id]) {
                            while let Ok(Some(row)) = rows.next() {
                                let mut values = Vec::with_capacity(cols.len());
                                for (idx, col_name) in cols.iter().enumerate() {
                                    let v = if col_name.eq_ignore_ascii_case("app_data_dir") {
                                        rusqlite::types::Value::Text(
                                            dst_ag.to_string_lossy().to_string(),
                                        )
                                    } else {
                                        row.get::<_, rusqlite::types::Value>(idx)
                                            .unwrap_or(rusqlite::types::Value::Null)
                                    };
                                    values.push(v);
                                }
                                let _ = dst_conn.execute(
                                    &ins_sql,
                                    rusqlite::params_from_iter(values.iter()),
                                );
                                copied += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(copied)
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ProfileActivityStats {
    pub conversations_count: usize,
    pub last_active_at: Option<i64>,
    pub recent_turns_5h: usize,
}

pub fn profile_activity_stats(profiles_root: &Path, profile_name: &str) -> ProfileActivityStats {
    let brain_dir = profiles_root
        .join(profile_name)
        .join("home")
        .join(".gemini")
        .join("antigravity")
        .join("brain");

    let Ok(entries) = fs::read_dir(&brain_dir) else {
        return ProfileActivityStats::default();
    };

    let now = now_unix();
    let five_hours_ago = now.saturating_sub(5 * 3600);
    let mut conversations_count = 0usize;
    let mut last_active_at: Option<i64> = None;
    let mut recent_turns_5h = 0usize;

    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        conversations_count += 1;

        let transcript = p
            .join(".system_generated")
            .join("logs")
            .join("transcript.jsonl");
        let meta = fs::metadata(&transcript).or_else(|_| entry.metadata());
        if let Ok(m) = meta {
            if let Ok(sys_t) = m.modified() {
                if let Ok(dur) = sys_t.duration_since(UNIX_EPOCH) {
                    let ts = dur.as_secs() as i64;
                    if last_active_at.is_none_or(|prev| ts > prev) {
                        last_active_at = Some(ts);
                    }
                    if ts >= five_hours_ago && transcript.is_file() {
                        if let Ok(raw) = fs::read_to_string(&transcript) {
                            recent_turns_5h += raw
                                .lines()
                                .filter(|l| l.contains("\"USER_INPUT\""))
                                .count();
                        }
                    }
                }
            }
        }
    }

    ProfileActivityStats {
        conversations_count,
        last_active_at,
        recent_turns_5h,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fts5_memory_and_chat_roundtrip() {
        let base = std::env::temp_dir().join(format!("antipod_mem_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let db_path = base.join("mem.db");

        let id = save_memory_at(
            "global",
            "Правило прокси",
            "Всегда использовать SOCKS5 мост для аккаунта work",
            "proxy,work",
            "work",
            &db_path,
        )
        .expect("save memory");
        assert!(id > 0);

        let hits = search_memories_at("SOCKS5", Some("work"), 10, &db_path).expect("search memory");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "Правило прокси");

        let profiles_root = base.join("AntiPodProfiles");
        let conv_dir = profiles_root
            .join("personal")
            .join("home")
            .join(".gemini")
            .join("antigravity")
            .join("brain")
            .join("conv-1");
        fs::create_dir_all(&conv_dir).expect("conv dir");
        fs::write(
            conv_dir.join("task.md"),
            "# Fix Tray Icon\nEnsure Shell_NotifyIconW receives a valid icon.",
        )
        .expect("write md");

        let stats = reindex_profile_chats_at(&profiles_root, &db_path).expect("reindex");
        assert_eq!(stats.profiles_scanned, 1);
        assert_eq!(stats.documents_indexed, 1);

        let chat_hits = search_chats_at("Shell_NotifyIconW", 10, &db_path).expect("search chats");
        assert_eq!(chat_hits.len(), 1);
        assert_eq!(chat_hits[0].profile_name, "personal");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn agent_task_queue_lifecycle() {
        let base = std::env::temp_dir().join(format!("antipod_tasks_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let db_path = base.join("mem.db");

        let t = create_agent_task_at(
            "antipod",
            "Написать тесты для прокси",
            "Проверить HTTP/SOCKS5",
            "antipod/opencode-1",
            Some("code"),
            Some("crates/antipod-core/src/proxy.rs"),
            Some("review"),
            &db_path,
        )
        .expect("create task");
        assert_eq!(t.status, "open");
        assert_eq!(t.role_tag, "code");

        claim_agent_task_at(t.id, "opencode-1", None, None, &db_path).expect("claim 1");
        assert!(claim_agent_task_at(t.id, "claude-2", None, None, &db_path).is_err());

        let locks = list_file_locks_at(Some("antipod"), &db_path).expect("locks");
        assert_eq!(locks.len(), 1);
        assert_eq!(locks[0].files[0], "crates/antipod-core/src/proxy.rs");

        set_agent_task_stage_at(t.id, "review", Some("Готово к ревью"), &db_path).expect("review");
        complete_agent_task_at(t.id, Some("opencode-1"), "Все тесты зелёные", &db_path)
            .expect("complete");
        let list = list_agent_tasks_at(Some("antipod"), Some("done"), 10, &db_path).expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].assigned_to, "opencode-1");
        assert_eq!(list[0].result_summary, "Все тесты зелёные");

        let brief = save_project_brief_at("antipod", "Стабильный мульти-агент", "Без unwrap()", &db_path)
            .expect("brief");
        assert_eq!(brief.goal, "Стабильный мульти-агент");
        let loaded_brief = get_project_brief_at("antipod", &db_path).expect("get brief").expect("some");
        assert_eq!(loaded_brief.rules, "Без unwrap()");

        let events = list_team_events_at(10, &db_path).expect("events");
        assert!(events.len() >= 4);

        let _ = fs::remove_dir_all(&base);
    }
}
