use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::config::LaunchMode;
use crate::discovery::resolve_antigravity_exe;
use crate::CoreError;

const PATCH_START: &str = "\n/* ANTIPOD_RU_PATCH_START */\n";
const PATCH_END: &str = "\n/* ANTIPOD_RU_PATCH_END */\n";
const ASAR_BLOCK_SIZE: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct RussianPatchStatus {
    pub supported: bool,
    pub patched: bool,
    pub has_backup: bool,
    pub target_path: Option<String>,
}

enum PatchTarget {
    Asar(PathBuf),
    LooseJs(PathBuf),
}

fn find_patch_target(custom_exe: Option<&PathBuf>) -> Option<PatchTarget> {
    let exe = resolve_antigravity_exe(LaunchMode::App, custom_exe)
        .or_else(|_| resolve_antigravity_exe(LaunchMode::Ide, custom_exe))
        .ok()?;
    let root = exe.parent()?;

    let asar = root.join("resources").join("app.asar");
    if asar.exists() {
        return Some(PatchTarget::Asar(asar));
    }

    let loose_candidates = [
        root.join("resources")
            .join("app")
            .join("out")
            .join("vs")
            .join("workbench")
            .join("workbench.desktop.main.js"),
        root.join("resources")
            .join("app")
            .join("out")
            .join("vs")
            .join("code")
            .join("electron-sandbox")
            .join("workbench")
            .join("workbench.js"),
    ];
    loose_candidates
        .into_iter()
        .find(|p| p.exists())
        .map(PatchTarget::LooseJs)
}

fn backup_path_for(target: &Path) -> PathBuf {
    let mut os = target.as_os_str().to_os_string();
    os.push(".antipod.bak");
    PathBuf::from(os)
}

pub fn russian_patch_status(custom_exe: Option<&PathBuf>) -> RussianPatchStatus {
    let Some(target) = find_patch_target(custom_exe) else {
        return RussianPatchStatus {
            supported: false,
            patched: false,
            has_backup: false,
            target_path: None,
        };
    };

    match target {
        PatchTarget::Asar(asar_path) => {
            let backup = backup_path_for(&asar_path);
            let patched = is_asar_patched(&asar_path).unwrap_or(false);
            RussianPatchStatus {
                supported: true,
                patched,
                has_backup: backup.exists(),
                target_path: Some(asar_path.to_string_lossy().to_string()),
            }
        }
        PatchTarget::LooseJs(js_path) => {
            let backup = backup_path_for(&js_path);
            let patched = fs::read_to_string(&js_path)
                .map(|s| s.contains(PATCH_START))
                .unwrap_or(false);
            RussianPatchStatus {
                supported: true,
                patched,
                has_backup: backup.exists(),
                target_path: Some(js_path.to_string_lossy().to_string()),
            }
        }
    }
}

pub fn apply_russian_patch(custom_exe: Option<&PathBuf>) -> Result<RussianPatchStatus, CoreError> {
    let target = find_patch_target(custom_exe).ok_or_else(|| {
        CoreError::BinaryNotFound(
            "Не найден app.asar или workbench.desktop.main.js рядом с Antigravity.exe".to_string(),
        )
    })?;

    match target {
        PatchTarget::Asar(asar_path) => {
            let backup = backup_path_for(&asar_path);
            if !backup.exists() {
                fs::copy(&asar_path, &backup)?;
            }
            patch_asar_file(&asar_path)?;
        }
        PatchTarget::LooseJs(js_path) => {
            let backup = backup_path_for(&js_path);
            if !backup.exists() {
                fs::copy(&js_path, &backup)?;
            }
            let mut content = fs::read_to_string(&js_path)?;
            strip_marker_block(&mut content);
            content.push_str(PATCH_START);
            content.push_str(RU_PATCH_JS);
            content.push_str(PATCH_END);
            fs::write(&js_path, content)?;
        }
    }

    Ok(russian_patch_status(custom_exe))
}

pub fn remove_russian_patch(custom_exe: Option<&PathBuf>) -> Result<RussianPatchStatus, CoreError> {
    let target = find_patch_target(custom_exe).ok_or_else(|| {
        CoreError::BinaryNotFound(
            "Не найден app.asar или workbench.desktop.main.js рядом с Antigravity.exe".to_string(),
        )
    })?;

    match target {
        PatchTarget::Asar(asar_path) => {
            let backup = backup_path_for(&asar_path);
            if backup.exists() {
                fs::copy(&backup, &asar_path).map_err(|e| {
                    CoreError::Process(format!(
                        "Не удалось восстановить app.asar (закройте все окна Antigravity): {e}"
                    ))
                })?;
            } else {
                return Err(CoreError::Config(
                    "Резервная копия app.asar.antipod.bak не найдена".to_string(),
                ));
            }
        }
        PatchTarget::LooseJs(js_path) => {
            let backup = backup_path_for(&js_path);
            if backup.exists() {
                fs::copy(&backup, &js_path)?;
            } else {
                let mut content = fs::read_to_string(&js_path)?;
                strip_marker_block(&mut content);
                fs::write(&js_path, content)?;
            }
        }
    }

    Ok(russian_patch_status(custom_exe))
}

fn strip_marker_block(content: &mut String) {
    if let Some(start) = content.find(PATCH_START) {
        if let Some(end) = content[start..].find(PATCH_END) {
            content.replace_range(start..start + end + PATCH_END.len(), "");
        } else {
            content.truncate(start);
        }
    }
}

fn read_u32_le(buf: &[u8], offset: usize) -> Option<usize> {
    let slice: [u8; 4] = buf.get(offset..offset + 4)?.try_into().ok()?;
    Some(u32::from_le_bytes(slice) as usize)
}

fn parse_asar(buf: &[u8]) -> Result<(Value, usize), CoreError> {
    if buf.len() < 16 {
        return Err(CoreError::Config("Повреждён заголовок app.asar".to_string()));
    }
    let aligned_plus_8 = read_u32_le(buf, 4)
        .ok_or_else(|| CoreError::Config("Некорректный pickle app.asar".to_string()))?;
    let json_len = read_u32_le(buf, 12)
        .ok_or_else(|| CoreError::Config("Некорректная длина JSON в app.asar".to_string()))?;
    let header_end = 8 + aligned_plus_8;
    if 16 + json_len > header_end || header_end > buf.len() {
        return Err(CoreError::Config("Выход за границы заголовка app.asar".to_string()));
    }
    let json_str = std::str::from_utf8(&buf[16..16 + json_len])
        .map_err(|e| CoreError::Config(format!("Некорректный UTF-8 в app.asar: {e}")))?;
    let root: Value = serde_json::from_str(json_str)?;
    Ok((root, header_end))
}

fn find_preload_entry<'a>(node: &'a Value) -> Option<(usize, usize)> {
    let files = node.get("files")?.as_object()?;
    for (name, child) in files {
        if name == "preload.js" && !child.get("unpacked").and_then(Value::as_bool).unwrap_or(false)
        {
            let offset = child.get("offset")?.as_str()?.parse::<usize>().ok()?;
            let size = child.get("size")?.as_u64()? as usize;
            return Some((offset, size));
        }
        if child.get("files").is_some() {
            if let Some(found) = find_preload_entry(child) {
                return Some(found);
            }
        }
    }
    None
}

fn is_asar_patched(asar_path: &Path) -> Result<bool, CoreError> {
    let buf = fs::read(asar_path)?;
    let (root, header_end) = parse_asar(&buf)?;
    let Some((offset, size)) = find_preload_entry(&root) else {
        return Ok(false);
    };
    let start = header_end + offset;
    let end = start + size;
    let Some(slice) = buf.get(start..end) else {
        return Ok(false);
    };
    Ok(String::from_utf8_lossy(slice).contains(PATCH_START))
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn compute_integrity(data: &[u8]) -> Value {
    let hash = sha256_hex(data);
    let mut blocks = Vec::new();
    if data.is_empty() {
        blocks.push(Value::String(hash.clone()));
    } else {
        for chunk in data.chunks(ASAR_BLOCK_SIZE) {
            blocks.push(Value::String(sha256_hex(chunk)));
        }
    }
    json!({
        "algorithm": "SHA256",
        "hash": hash,
        "blockSize": ASAR_BLOCK_SIZE,
        "blocks": blocks
    })
}

fn collect_packed_files<'a>(
    node: &'a mut Value,
    out_before_or_after: &mut Vec<(usize, usize, String)>,
    path_prefix: &str,
) {
    let Some(files) = node.get_mut("files").and_then(Value::as_object_mut) else {
        return;
    };
    for (name, child) in files.iter_mut() {
        let full = if path_prefix.is_empty() {
            name.clone()
        } else {
            format!("{path_prefix}/{name}")
        };
        if child.get("files").is_some() {
            collect_packed_files(child, out_before_or_after, &full);
        } else if !child.get("unpacked").and_then(Value::as_bool).unwrap_or(false) {
            if let (Some(off), Some(sz)) = (
                child
                    .get("offset")
                    .and_then(Value::as_str)
                    .and_then(|s| s.parse::<usize>().ok()),
                child.get("size").and_then(Value::as_u64).map(|n| n as usize),
            ) {
                out_before_or_after.push((off, sz, full));
            }
        }
    }
}

fn update_tree_entries(
    node: &mut Value,
    target_offset: usize,
    delta: isize,
    new_preload_size: usize,
    new_preload_integrity: &Value,
) {
    let Some(files) = node.get_mut("files").and_then(Value::as_object_mut) else {
        return;
    };
    for (name, child) in files.iter_mut() {
        if child.get("files").is_some() {
            update_tree_entries(
                child,
                target_offset,
                delta,
                new_preload_size,
                new_preload_integrity,
            );
            continue;
        }
        if child.get("unpacked").and_then(Value::as_bool).unwrap_or(false) {
            continue;
        }
        let Some(off) = child
            .get("offset")
            .and_then(Value::as_str)
            .and_then(|s| s.parse::<usize>().ok())
        else {
            continue;
        };
        if name == "preload.js" && off == target_offset {
            if let Some(obj) = child.as_object_mut() {
                obj.insert("size".to_string(), json!(new_preload_size));
                if obj.contains_key("integrity") {
                    obj.insert("integrity".to_string(), new_preload_integrity.clone());
                }
            }
        } else if off > target_offset {
            let shifted = (off as isize + delta) as usize;
            if let Some(obj) = child.as_object_mut() {
                obj.insert("offset".to_string(), Value::String(shifted.to_string()));
            }
        }
    }
}

fn patch_asar_file(asar_path: &Path) -> Result<(), CoreError> {
    let buf = fs::read(asar_path)?;
    let (mut root, header_end) = parse_asar(&buf)?;
    let (target_offset, target_size) = find_preload_entry(&root).ok_or_else(|| {
        CoreError::Config("Внутри app.asar не найден файл preload.js".to_string())
    })?;

    let payload_start = header_end + target_offset;
    let payload_end = payload_start + target_size;
    if payload_end > buf.len() {
        return Err(CoreError::Config("Некорректное смещение preload.js в app.asar".to_string()));
    }

    let mut preload_text = String::from_utf8_lossy(&buf[payload_start..payload_end]).to_string();
    strip_marker_block(&mut preload_text);
    preload_text.push_str(PATCH_START);
    preload_text.push_str(RU_PATCH_JS);
    preload_text.push_str(PATCH_END);
    let new_preload_bytes = preload_text.into_bytes();

    let delta = new_preload_bytes.len() as isize - target_size as isize;
    let new_integrity = compute_integrity(&new_preload_bytes);

    let mut check_vec = Vec::new();
    collect_packed_files(&mut root, &mut check_vec, "");
    update_tree_entries(
        &mut root,
        target_offset,
        delta,
        new_preload_bytes.len(),
        &new_integrity,
    );

    let new_json_bytes = serde_json::to_vec(&root)?;
    let json_len = new_json_bytes.len();
    let aligned_json_len = (json_len + 3) & !3;
    let padding = aligned_json_len - json_len;

    let mut out = Vec::with_capacity(16 + aligned_json_len + (buf.len() - header_end) + 8192);
    out.extend_from_slice(&4u32.to_le_bytes());
    out.extend_from_slice(&((aligned_json_len + 8) as u32).to_le_bytes());
    out.extend_from_slice(&((aligned_json_len + 4) as u32).to_le_bytes());
    out.extend_from_slice(&(json_len as u32).to_le_bytes());
    out.extend_from_slice(&new_json_bytes);
    out.resize(out.len() + padding, 0);

    out.extend_from_slice(&buf[header_end..payload_start]);
    out.extend_from_slice(&new_preload_bytes);
    out.extend_from_slice(&buf[payload_end..]);

    let tmp_path = asar_path.with_extension("asar.tmp");
    fs::write(&tmp_path, &out)?;
    fs::rename(&tmp_path, asar_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        CoreError::Process(format!(
            "Не удалось обновить app.asar (закройте все окна Antigravity перед патчем): {e}"
        ))
    })?;

    Ok(())
}

pub fn apply_profile_locale(user_data_dir: &Path, enable_ru: bool) -> Result<(), CoreError> {
    let user_dir = user_data_dir.join("User");
    fs::create_dir_all(&user_dir)?;
    let locale_path = user_dir.join("locale.json");

    let mut root: Value = if locale_path.exists() {
        let raw = fs::read_to_string(&locale_path)?;
        serde_json::from_str(&raw).unwrap_or_else(|_| Value::Object(Map::new()))
    } else {
        Value::Object(Map::new())
    };

    if !root.is_object() {
        root = Value::Object(Map::new());
    }
    if let Some(obj) = root.as_object_mut() {
        if enable_ru {
            obj.insert("locale".to_string(), Value::String("ru".to_string()));
        } else {
            obj.remove("locale");
        }
    }

    let formatted = serde_json::to_string_pretty(&root)?;
    fs::write(locale_path, formatted)?;
    Ok(())
}

const RU_PATCH_JS: &str = r#"(function(){
  try {
    if (typeof window === "undefined") return;
    if (window.__antipodRuPatchActive) return;
    window.__antipodRuPatchActive = true;
    const DICT = {
      "New Conversation": "Новый диалог",
      "New Chat": "Новый чат",
      "Accept all": "Принять всё",
      "Accept": "Принять",
      "Reject all": "Отклонить всё",
      "Reject": "Отклонить",
      "Review changes": "Просмотреть изменения",
      "Submit": "Отправить",
      "Planning": "Планирование",
      "Fast": "Быстрый",
      "Files": "Файлы",
      "Explorer": "Проводник",
      "Search": "Поиск",
      "Source Control": "Контроль версий",
      "Run and Debug": "Запуск и отладка",
      "Extensions": "Расширения",
      "Settings": "Настройки",
      "Terminal": "Терминал",
      "Problems": "Проблемы",
      "Output": "Вывод",
      "Debug Console": "Консоль отладки",
      "Artifacts": "Артефакты",
      "Task": "Задача",
      "Implementation Plan": "План реализации",
      "Walkthrough": "Итоги",
      "Cancel": "Отмена",
      "Close": "Закрыть",
      "Save": "Сохранить",
      "Delete": "Удалить",
      "Copy": "Копировать",
      "Model": "Модель",
      "Open": "Открыть",
      "Reload Window": "Перезагрузить окно",
      "Ask anything": "Спросите что угодно",
      "Thinking...": "Думаю...",
      "View": "Просмотр",
      "Edit": "Редактировать",
      "Proceed": "Продолжить",
      "Run command": "Выполнить команду"
    };

    function translateText(val) {
      if (!val) return val;
      const trimmed = val.trim();
      if (!trimmed) return val;
      const mapped = DICT[trimmed];
      if (!mapped) return val;
      return val.replace(trimmed, mapped);
    }

    function walk(root) {
      if (!root) return;
      const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT, null);
      let node;
      while ((node = walker.nextNode())) {
        const parent = node.parentElement;
        if (!parent) continue;
        const tag = parent.tagName;
        if (tag === "SCRIPT" || tag === "STYLE" || tag === "CODE" || tag === "PRE" || tag === "TEXTAREA" || tag === "INPUT") continue;
        if (parent.closest && parent.closest(".monaco-editor, code, pre, [contenteditable='true']")) continue;
        const next = translateText(node.nodeValue);
        if (next !== node.nodeValue) {
          node.nodeValue = next;
        }
      }
    }

    let scheduled = false;
    function scheduleWalk() {
      if (scheduled) return;
      scheduled = true;
      requestAnimationFrame(() => {
        scheduled = false;
        if (document.body) walk(document.body);
      });
    }

    const start = () => {
      if (!document.body) {
        setTimeout(start, 300);
        return;
      }
      walk(document.body);
      const obs = new MutationObserver(scheduleWalk);
      obs.observe(document.body, { childList: true, subtree: true });
    };
    if (document.readyState === "loading") {
      window.addEventListener("DOMContentLoaded", start);
    } else {
      start();
    }
  } catch (_) {}
})();"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn build_test_asar(preload: &[u8], trailing: &[u8]) -> Vec<u8> {
        let header = json!({
            "files": {
                "out": {
                    "files": {
                        "preload.js": {
                            "size": preload.len(),
                            "offset": "0",
                            "integrity": compute_integrity(preload)
                        },
                        "other.js": {
                            "size": trailing.len(),
                            "offset": preload.len().to_string(),
                            "integrity": compute_integrity(trailing)
                        }
                    }
                }
            }
        });
        let json_bytes = serde_json::to_vec(&header).expect("json");
        let aligned = (json_bytes.len() + 3) & !3;
        let mut out = Vec::new();
        out.extend_from_slice(&4u32.to_le_bytes());
        out.extend_from_slice(&((aligned + 8) as u32).to_le_bytes());
        out.extend_from_slice(&((aligned + 4) as u32).to_le_bytes());
        out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&json_bytes);
        out.resize(out.len() + (aligned - json_bytes.len()), 0);
        out.extend_from_slice(preload);
        out.extend_from_slice(trailing);
        out
    }

    #[test]
    fn patches_asar_preload_and_shifts_offsets() {
        let dir = std::env::temp_dir().join(format!("antipod_asar_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("mkdir");
        let asar_path = dir.join("app.asar");
        let preload = b"console.log('hi');";
        let trailing = b"console.log('after');";
        fs::write(&asar_path, build_test_asar(preload, trailing)).expect("write asar");

        assert!(!is_asar_patched(&asar_path).expect("check before"));
        patch_asar_file(&asar_path).expect("patch asar");
        assert!(is_asar_patched(&asar_path).expect("check after"));

        let patched_buf = fs::read(&asar_path).expect("read patched");
        let (root, header_end) = parse_asar(&patched_buf).expect("parse patched");
        let other = &root["files"]["out"]["files"]["other.js"];
        let other_off: usize = other["offset"].as_str().unwrap().parse().unwrap();
        let other_sz = other["size"].as_u64().unwrap() as usize;
        assert_eq!(
            &patched_buf[header_end + other_off..header_end + other_off + other_sz],
            trailing
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn writes_and_clears_locale_json() {
        let dir = std::env::temp_dir().join(format!("antipod_locale_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        apply_profile_locale(&dir, true).expect("set ru");
        let raw = fs::read_to_string(dir.join("User").join("locale.json")).expect("read");
        assert!(raw.contains("\"ru\""));

        apply_profile_locale(&dir, false).expect("clear ru");
        let raw2 = fs::read_to_string(dir.join("User").join("locale.json")).expect("read2");
        assert!(!raw2.contains("\"ru\""));

        let _ = fs::remove_dir_all(&dir);
    }
}
