use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Map, Value};

use crate::config::LaunchMode;
use crate::discovery::resolve_antigravity_exe;
use crate::CoreError;

const PATCH_START: &str = "\n/* ANTIPOD_RU_PATCH_START */\n";
const PATCH_END: &str = "\n/* ANTIPOD_RU_PATCH_END */\n";

#[derive(Debug, Clone, Serialize)]
pub struct RussianPatchStatus {
    pub supported: bool,
    pub patched: bool,
    pub has_backup: bool,
    pub target_path: Option<String>,
}

fn find_workbench_js(custom_exe: Option<&PathBuf>) -> Option<PathBuf> {
    let exe = resolve_antigravity_exe(LaunchMode::Ide, custom_exe)
        .or_else(|_| resolve_antigravity_exe(LaunchMode::App, custom_exe))
        .ok()?;
    let root = exe.parent()?;
    let candidates = [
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
    candidates.into_iter().find(|p| p.exists())
}

fn backup_path_for(target: &Path) -> PathBuf {
    let mut os = target.as_os_str().to_os_string();
    os.push(".antipod.bak");
    PathBuf::from(os)
}

pub fn russian_patch_status(custom_exe: Option<&PathBuf>) -> RussianPatchStatus {
    let Some(target) = find_workbench_js(custom_exe) else {
        return RussianPatchStatus {
            supported: false,
            patched: false,
            has_backup: false,
            target_path: None,
        };
    };
    let backup = backup_path_for(&target);
    let patched = fs::read_to_string(&target)
        .map(|s| s.contains(PATCH_START))
        .unwrap_or(false);
    RussianPatchStatus {
        supported: true,
        patched,
        has_backup: backup.exists(),
        target_path: Some(target.to_string_lossy().to_string()),
    }
}

pub fn apply_russian_patch(custom_exe: Option<&PathBuf>) -> Result<RussianPatchStatus, CoreError> {
    let target = find_workbench_js(custom_exe).ok_or_else(|| {
        CoreError::BinaryNotFound(
            "Не найден файл workbench.desktop.main.js рядом с Antigravity.exe".to_string(),
        )
    })?;

    let backup = backup_path_for(&target);
    if !backup.exists() {
        fs::copy(&target, &backup)?;
    }

    let mut content = fs::read_to_string(&target)?;
    if let Some(start) = content.find(PATCH_START) {
        if let Some(end) = content[start..].find(PATCH_END) {
            content.replace_range(start..start + end + PATCH_END.len(), "");
        } else {
            content.truncate(start);
        }
    }

    content.push_str(PATCH_START);
    content.push_str(RU_PATCH_JS);
    content.push_str(PATCH_END);
    fs::write(&target, content)?;

    Ok(russian_patch_status(custom_exe))
}

pub fn remove_russian_patch(custom_exe: Option<&PathBuf>) -> Result<RussianPatchStatus, CoreError> {
    let target = find_workbench_js(custom_exe).ok_or_else(|| {
        CoreError::BinaryNotFound(
            "Не найден файл workbench.desktop.main.js рядом с Antigravity.exe".to_string(),
        )
    })?;

    let backup = backup_path_for(&target);
    if backup.exists() {
        fs::copy(&backup, &target)?;
    } else {
        let mut content = fs::read_to_string(&target)?;
        if let Some(start) = content.find(PATCH_START) {
            if let Some(end) = content[start..].find(PATCH_END) {
                content.replace_range(start..start + end + PATCH_END.len(), "");
            } else {
                content.truncate(start);
            }
            fs::write(&target, content)?;
        }
    }

    Ok(russian_patch_status(custom_exe))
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
    "Thought for": "Размышления:",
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
      walk(document.body);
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
  start();
})();"#;

#[cfg(test)]
mod tests {
    use super::*;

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
