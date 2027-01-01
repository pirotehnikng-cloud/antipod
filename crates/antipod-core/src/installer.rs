use std::env;
use std::path::PathBuf;
use std::process::Command;

use serde::Serialize;

use crate::config::{AppConfig, LaunchMode};
use crate::discovery::resolve_antigravity_exe;
use crate::CoreError;

#[derive(Debug, Clone, Serialize)]
pub struct InstallerItemStatus {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description_ru: String,
    pub description_en: String,
    pub installed: bool,
    pub detected_path: Option<String>,
    pub install_method: String,
    pub install_hint: String,
    pub website_url: String,
    pub engine_hint: Option<String>,
    pub command_hint: Option<String>,
    pub installable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct InstallRunResult {
    pub id: String,
    pub name: String,
    pub ok: bool,
    pub exit_code: i32,
    pub log: String,
    pub detected_path: Option<String>,
}

#[derive(Clone, Copy)]
enum InstallStrategy {
    Winget {
        id: &'static str,
        npm_fallback: Option<&'static str>,
    },
    Npm(&'static str),
    UvOrPip(&'static str),
    WebsiteOnly,
}

struct ToolSpec {
    id: &'static str,
    name: &'static str,
    category: &'static str,
    description_ru: &'static str,
    description_en: &'static str,
    binaries: &'static [&'static str],
    known_rel_paths: &'static [&'static str],
    strategy: InstallStrategy,
    install_method: &'static str,
    install_hint: &'static str,
    website_url: &'static str,
    engine_hint: Option<&'static str>,
    command_hint: Option<&'static str>,
}

const CATALOG: &[ToolSpec] = &[
    ToolSpec {
        id: "antigravity",
        name: "Google Antigravity",
        category: "ide",
        description_ru: "Основная AI-IDE от Google. AntiPod запускает десятки профилей Antigravity с разными аккаунтами, куками и прокси.",
        description_en: "Google's flagship AI IDE. AntiPod runs multiple isolated Antigravity accounts with separate sessions and proxies.",
        binaries: &["Antigravity.exe", "Antigravity IDE.exe", "antigravity.cmd", "agy.cmd"],
        known_rel_paths: &[
            "LOCALAPPDATA\\Programs\\Antigravity\\Antigravity.exe",
            "LOCALAPPDATA\\Programs\\Antigravity IDE\\Antigravity IDE.exe",
            "LOCALAPPDATA\\Programs\\Antigravity\\Antigravity IDE.exe",
        ],
        strategy: InstallStrategy::Winget {
            id: "Google.Antigravity",
            npm_fallback: None,
        },
        install_method: "winget",
        install_hint: "winget install --id Google.Antigravity -e",
        website_url: "https://antigravity.google",
        engine_hint: Some("antigravity"),
        command_hint: None,
    },
    ToolSpec {
        id: "cursor",
        name: "Cursor",
        category: "ide",
        description_ru: "Популярная AI-IDE на базе VS Code. Поддерживает изолированный запуск и синхронизацию MCP памяти в AntiPod.",
        description_en: "AI-first VS Code IDE with multi-file Composer. Integrates with AntiPod MCP memory and isolated profiles.",
        binaries: &["Cursor.exe", "cursor.cmd"],
        known_rel_paths: &[
            "LOCALAPPDATA\\Programs\\cursor\\Cursor.exe",
            "LOCALAPPDATA\\Programs\\Cursor\\Cursor.exe",
        ],
        strategy: InstallStrategy::Winget {
            id: "Anysphere.Cursor",
            npm_fallback: None,
        },
        install_method: "winget",
        install_hint: "winget install --id Anysphere.Cursor -e",
        website_url: "https://cursor.com",
        engine_hint: Some("cursor"),
        command_hint: Some("cursor"),
    },
    ToolSpec {
        id: "kiro",
        name: "Kiro (AWS)",
        category: "ide",
        description_ru: "Агентная IDE от Amazon со структурным планированием спецификаций и задач.",
        description_en: "Amazon's agentic IDE with spec-driven development and task execution.",
        binaries: &["Kiro.exe", "kiro.cmd"],
        known_rel_paths: &[
            "LOCALAPPDATA\\Programs\\Kiro\\Kiro.exe",
        ],
        strategy: InstallStrategy::Winget {
            id: "Amazon.Kiro",
            npm_fallback: None,
        },
        install_method: "winget",
        install_hint: "winget install --id Amazon.Kiro -e",
        website_url: "https://kiro.dev",
        engine_hint: Some("custom_cli"),
        command_hint: Some("kiro"),
    },
    ToolSpec {
        id: "vscode",
        name: "Visual Studio Code",
        category: "ide",
        description_ru: "Классический редактор кода — удобно ставить под расширения Cline, Roo Code или GitHub Copilot.",
        description_en: "Classic VS Code editor — great host for Cline, Roo Code, or GitHub Copilot extensions.",
        binaries: &["Code.exe", "code.cmd"],
        known_rel_paths: &[
            "LOCALAPPDATA\\Programs\\Microsoft VS Code\\Code.exe",
            "ProgramFiles\\Microsoft VS Code\\Code.exe",
        ],
        strategy: InstallStrategy::Winget {
            id: "Microsoft.VisualStudioCode",
            npm_fallback: None,
        },
        install_method: "winget",
        install_hint: "winget install --id Microsoft.VisualStudioCode -e",
        website_url: "https://code.visualstudio.com",
        engine_hint: Some("custom_cli"),
        command_hint: Some("code"),
    },
    ToolSpec {
        id: "windsurf",
        name: "Windsurf",
        category: "ide",
        description_ru: "AI-IDE от Codeium с каскадными правками. Официальный установщик скачивается с сайта Windsurf.",
        description_en: "Codeium's AI IDE with Cascade flows. Official Windows installer is downloaded from windsurf.com.",
        binaries: &["Windsurf.exe", "windsurf.cmd"],
        known_rel_paths: &[
            "LOCALAPPDATA\\Programs\\Windsurf\\Windsurf.exe",
        ],
        strategy: InstallStrategy::WebsiteOnly,
        install_method: "website",
        install_hint: "https://windsurf.com/download",
        website_url: "https://windsurf.com/download",
        engine_hint: Some("custom_cli"),
        command_hint: Some("windsurf"),
    },
    ToolSpec {
        id: "claude_code",
        name: "Claude Code",
        category: "cli",
        description_ru: "Терминальный агент Anthropic. Работает как с аккаунтом Claude, так и через API DeepSeek / OpenRouter.",
        description_en: "Anthropic's terminal coding agent. Works with Claude accounts or DeepSeek / OpenRouter endpoints.",
        binaries: &["claude.exe", "claude.cmd", "claude"],
        known_rel_paths: &[
            "USERPROFILE\\.local\\bin\\claude.exe",
            "APPDATA\\npm\\claude.cmd",
        ],
        strategy: InstallStrategy::Winget {
            id: "Anthropic.ClaudeCode",
            npm_fallback: Some("@anthropic-ai/claude-code"),
        },
        install_method: "winget / npm",
        install_hint: "winget install --id Anthropic.ClaudeCode -e",
        website_url: "https://claude.ai/code",
        engine_hint: Some("claude_code"),
        command_hint: Some("claude"),
    },
    ToolSpec {
        id: "codex",
        name: "OpenAI Codex CLI",
        category: "cli",
        description_ru: "Официальный терминальный агент OpenAI для анализа и правки репозиториев (ставится через npm / Node.js).",
        description_en: "OpenAI's terminal coding agent for workspace edits and shell tasks (installed via npm / Node.js).",
        binaries: &["codex.cmd", "codex.exe", "codex"],
        known_rel_paths: &["APPDATA\\npm\\codex.cmd"],
        strategy: InstallStrategy::Npm("@openai/codex"),
        install_method: "npm",
        install_hint: "npm install -g @openai/codex",
        website_url: "https://github.com/openai/codex",
        engine_hint: Some("codex"),
        command_hint: Some("codex"),
    },
    ToolSpec {
        id: "gemini_cli",
        name: "Gemini CLI",
        category: "cli",
        description_ru: "Официальный CLI-агент Google под модели Gemini (удобно переключать разные Google-аккаунты и прокси в AntiPod).",
        description_en: "Google's official Gemini terminal agent (pairs cleanly with per-profile accounts and proxies in AntiPod).",
        binaries: &["gemini.cmd", "gemini.exe", "gemini"],
        known_rel_paths: &["APPDATA\\npm\\gemini.cmd"],
        strategy: InstallStrategy::Npm("@google/gemini-cli"),
        install_method: "npm",
        install_hint: "npm install -g @google/gemini-cli",
        website_url: "https://github.com/google-gemini/gemini-cli",
        engine_hint: Some("custom_cli"),
        command_hint: Some("gemini"),
    },
    ToolSpec {
        id: "opencode",
        name: "OpenCode CLI",
        category: "cli",
        description_ru: "Открытый терминальный агент с поддержкой десятков провайдеров (если нужен именно внешний CLI помимо API Агента).",
        description_en: "Open-source multi-provider terminal coding agent (optional alongside AntiPod's built-in API Agent).",
        binaries: &["opencode.exe", "opencode.cmd", "opencode"],
        known_rel_paths: &["APPDATA\\npm\\opencode.cmd"],
        strategy: InstallStrategy::Winget {
            id: "Anomaly.OpenCode",
            npm_fallback: Some("opencode-ai"),
        },
        install_method: "winget / npm",
        install_hint: "winget install --id Anomaly.OpenCode -e",
        website_url: "https://opencode.ai",
        engine_hint: Some("opencode"),
        command_hint: Some("opencode"),
    },
    ToolSpec {
        id: "goose",
        name: "Goose CLI",
        category: "cli",
        description_ru: "Открытый инженерный агент от Block / Linux Foundation с нативной поддержкой MCP-серверов.",
        description_en: "Open-source extensible agent by Block / Linux Foundation with native MCP support.",
        binaries: &["goose.exe", "goose.cmd", "goose"],
        known_rel_paths: &["USERPROFILE\\.local\\bin\\goose.exe"],
        strategy: InstallStrategy::Winget {
            id: "AgenticAIFoundation.gooseCLI",
            npm_fallback: None,
        },
        install_method: "winget",
        install_hint: "winget install --id AgenticAIFoundation.gooseCLI -e",
        website_url: "https://block.github.io/goose/",
        engine_hint: Some("custom_cli"),
        command_hint: Some("goose"),
    },
    ToolSpec {
        id: "aider",
        name: "Aider",
        category: "cli",
        description_ru: "Классический CLI-ассистент для работы с кодом и авто-коммитами в Git по любым API-ключам (ставится через uv/pip).",
        description_en: "Battle-tested BYOK CLI pair programmer with AST repo maps and auto Git commits (via uv/pip).",
        binaries: &["aider.exe", "aider"],
        known_rel_paths: &[
            "USERPROFILE\\.local\\bin\\aider.exe",
            "APPDATA\\Python\\Scripts\\aider.exe",
        ],
        strategy: InstallStrategy::UvOrPip("aider-chat"),
        install_method: "uv / pip",
        install_hint: "uv tool install aider-chat",
        website_url: "https://aider.chat",
        engine_hint: Some("custom_cli"),
        command_hint: Some("aider"),
    },
    ToolSpec {
        id: "deepcode",
        name: "DeepCode CLI (DeepSeek)",
        category: "cli",
        description_ru: "CLI-ассистент под модели DeepSeek с поддержкой режима размышления (thinking) и MCP.",
        description_en: "DeepSeek-focused npm coding CLI with reasoning effort controls and MCP.",
        binaries: &["deepcode.cmd", "deepcode.exe", "deepcode"],
        known_rel_paths: &["APPDATA\\npm\\deepcode.cmd"],
        strategy: InstallStrategy::Npm("@vegamo/deepcode-cli"),
        install_method: "npm",
        install_hint: "npm install -g @vegamo/deepcode-cli",
        website_url: "https://www.npmjs.com/package/@vegamo/deepcode-cli",
        engine_hint: Some("custom_cli"),
        command_hint: Some("deepcode"),
    },
    ToolSpec {
        id: "ollama",
        name: "Ollama",
        category: "runtime",
        description_ru: "Локальный запуск LLM-моделей (Qwen Coder, DeepSeek, Llama) на вашем ПК без интернета и API-ключей.",
        description_en: "Run local LLMs (Qwen Coder, DeepSeek, Llama) offline on your PC and connect them in API Agent.",
        binaries: &["ollama.exe", "ollama"],
        known_rel_paths: &[
            "LOCALAPPDATA\\Programs\\Ollama\\ollama.exe",
            "ProgramFiles\\Ollama\\ollama.exe",
        ],
        strategy: InstallStrategy::Winget {
            id: "Ollama.Ollama",
            npm_fallback: None,
        },
        install_method: "winget",
        install_hint: "winget install --id Ollama.Ollama -e",
        website_url: "https://ollama.com",
        engine_hint: None,
        command_hint: None,
    },
    ToolSpec {
        id: "git",
        name: "Git for Windows",
        category: "runtime",
        description_ru: "Обязателен для изоляции веток Git Worktree, Merge и эстафеты репозитория в Команде 2.0.",
        description_en: "Required for Git Worktree isolation, branch overlap checks, and 1-click Merge in Team 2.0.",
        binaries: &["git.exe"],
        known_rel_paths: &[
            "ProgramFiles\\Git\\cmd\\git.exe",
            "LOCALAPPDATA\\Programs\\Git\\cmd\\git.exe",
        ],
        strategy: InstallStrategy::Winget {
            id: "Git.Git",
            npm_fallback: None,
        },
        install_method: "winget",
        install_hint: "winget install --id Git.Git -e",
        website_url: "https://git-scm.com",
        engine_hint: None,
        command_hint: None,
    },
    ToolSpec {
        id: "nodejs",
        name: "Node.js (LTS)",
        category: "runtime",
        description_ru: "Среда выполнения и менеджер пакетов npm — нужен для установки Codex CLI, Gemini CLI, DeepCode и MCP.",
        description_en: "Node.js & npm runtime — required to install Codex CLI, Gemini CLI, DeepCode, and Node MCP servers.",
        binaries: &["node.exe"],
        known_rel_paths: &[
            "ProgramFiles\\nodejs\\node.exe",
            "LOCALAPPDATA\\Programs\\nodejs\\node.exe",
        ],
        strategy: InstallStrategy::Winget {
            id: "OpenJS.NodeJS.LTS",
            npm_fallback: None,
        },
        install_method: "winget",
        install_hint: "winget install --id OpenJS.NodeJS.LTS -e",
        website_url: "https://nodejs.org",
        engine_hint: None,
        command_hint: None,
    },
    ToolSpec {
        id: "uv",
        name: "uv (Python Tool Manager)",
        category: "runtime",
        description_ru: "Быстрый менеджер Python и CLI-утилит (нужен для Aider и Python-инструментов без конфликтов версий).",
        description_en: "Ultra-fast Python & tool manager (installs Aider and Python MCP tools cleanly).",
        binaries: &["uv.exe"],
        known_rel_paths: &["USERPROFILE\\.local\\bin\\uv.exe"],
        strategy: InstallStrategy::Winget {
            id: "astral-sh.uv",
            npm_fallback: None,
        },
        install_method: "winget",
        install_hint: "winget install --id astral-sh.uv -e",
        website_url: "https://docs.astral.sh/uv/",
        engine_hint: None,
        command_hint: None,
    },
];

fn expand_known_path(pattern: &str) -> Option<PathBuf> {
    let (var, rest) = pattern.split_once('\\')?;
    let base = env::var(var).ok()?;
    let trimmed = base.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(PathBuf::from(trimmed).join(rest))
}

fn extra_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(appdata) = env::var("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("npm"));
    }
    if let Ok(profile) = env::var("USERPROFILE") {
        dirs.push(PathBuf::from(profile).join(".local").join("bin"));
    }
    if let Ok(local) = env::var("LOCALAPPDATA") {
        let local_pb = PathBuf::from(&local);
        dirs.push(local_pb.join("Microsoft").join("WinGet").join("Links"));
        if let Ok(pkgs) = std::fs::read_dir(local_pb.join("Microsoft").join("WinGet").join("Packages")) {
            for entry in pkgs.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if let Ok(sub) = std::fs::read_dir(&p) {
                        for item in sub.flatten() {
                            if item.path().is_dir() {
                                dirs.push(item.path());
                            }
                        }
                    }
                    dirs.push(p);
                }
            }
        }
    }
    dirs
}

fn find_in_path_list(binaries: &[&str], path_val: &str, extra_dirs: &[PathBuf]) -> Option<PathBuf> {
    for dir in env::split_paths(path_val).chain(extra_dirs.iter().cloned()) {
        for bin in binaries {
            let cand = dir.join(bin);
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn detect_tool_path(spec: &ToolSpec, cfg: &AppConfig) -> Option<PathBuf> {
    if spec.id == "antigravity" {
        if let Ok(p) = resolve_antigravity_exe(LaunchMode::Ide, cfg.exe_path.as_ref()) {
            return Some(p);
        }
        if let Ok(p) = resolve_antigravity_exe(LaunchMode::App, cfg.exe_path.as_ref()) {
            return Some(p);
        }
    }

    for rel in spec.known_rel_paths {
        if let Some(cand) = expand_known_path(rel) {
            if cand.is_file() {
                return Some(cand);
            }
        }
    }

    let path_val = env::var("PATH").unwrap_or_default();
    let extras = extra_search_dirs();
    find_in_path_list(spec.binaries, &path_val, &extras)
}

pub fn scan_installable_tools(cfg: &AppConfig) -> Vec<InstallerItemStatus> {
    CATALOG
        .iter()
        .map(|spec| {
            let detected = detect_tool_path(spec, cfg).map(|p| p.to_string_lossy().to_string());
            InstallerItemStatus {
                id: spec.id.to_string(),
                name: spec.name.to_string(),
                category: spec.category.to_string(),
                description_ru: spec.description_ru.to_string(),
                description_en: spec.description_en.to_string(),
                installed: detected.is_some(),
                detected_path: detected,
                install_method: spec.install_method.to_string(),
                install_hint: spec.install_hint.to_string(),
                website_url: spec.website_url.to_string(),
                engine_hint: spec.engine_hint.map(ToString::to_string),
                command_hint: spec.command_hint.map(ToString::to_string),
                installable: !matches!(spec.strategy, InstallStrategy::WebsiteOnly),
            }
        })
        .collect()
}

fn configure_hidden_windows(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = cmd;
}

fn apply_proxy_env(cmd: &mut Command, proxy_url: Option<&str>) {
    if let Some(px) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        cmd.env("HTTP_PROXY", px)
            .env("HTTPS_PROXY", px)
            .env("ALL_PROXY", px)
            .env("npm_config_proxy", px)
            .env("npm_config_https_proxy", px);
    }
}

fn run_captured(mut cmd: Command) -> Result<(bool, i32, String), CoreError> {
    configure_hidden_windows(&mut cmd);
    let out = cmd
        .output()
        .map_err(|e| CoreError::Process(format!("Не удалось запустить установщик: {e}")))?;
    let code = out.status.code().unwrap_or(if out.status.success() { 0 } else { 1 });
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let combined = match (stdout.is_empty(), stderr.is_empty()) {
        (true, true) => String::new(),
        (false, true) => stdout,
        (true, false) => stderr,
        (false, false) => format!("{stdout}\n{stderr}"),
    };
    Ok((out.status.success(), code, combined))
}

fn find_winget_exe() -> Option<PathBuf> {
    let path_val = env::var("PATH").unwrap_or_default();
    let extras = extra_search_dirs();
    find_in_path_list(&["winget.exe"], &path_val, &extras)
}

fn find_npm_exe() -> Option<PathBuf> {
    let path_val = env::var("PATH").unwrap_or_default();
    let mut extras = extra_search_dirs();
    if let Ok(pf) = env::var("ProgramFiles") {
        extras.push(PathBuf::from(pf).join("nodejs"));
    }
    find_in_path_list(&["npm.cmd", "npm.exe"], &path_val, &extras)
}

fn find_uv_exe() -> Option<PathBuf> {
    let path_val = env::var("PATH").unwrap_or_default();
    let extras = extra_search_dirs();
    find_in_path_list(&["uv.exe"], &path_val, &extras)
}

fn run_winget_install(package_id: &str, proxy_url: Option<&str>) -> Result<(bool, i32, String), CoreError> {
    let winget = find_winget_exe().ok_or_else(|| {
        CoreError::BinaryNotFound(
            "Менеджер пакетов winget не найден в Windows (установите App Installer из Microsoft Store).".to_string(),
        )
    })?;
    let mut cmd = Command::new(winget);
    cmd.args([
        "install",
        "--id",
        package_id,
        "-e",
        "--accept-source-agreements",
        "--accept-package-agreements",
    ]);
    if let Some(px) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        cmd.args(["--proxy", px]);
    }
    apply_proxy_env(&mut cmd, proxy_url);
    run_captured(cmd)
}

fn run_npm_install(pkg: &str, proxy_url: Option<&str>) -> Result<(bool, i32, String), CoreError> {
    let npm = find_npm_exe().ok_or_else(|| {
        CoreError::BinaryNotFound(
            "npm не найден. Сначала установите «Node.js (LTS)» в разделе Установщик.".to_string(),
        )
    })?;
    let mut cmd = if npm.extension().and_then(|e| e.to_str()) == Some("cmd") {
        let mut c = Command::new("cmd");
        c.args(["/C", &npm.to_string_lossy(), "install", "-g", pkg]);
        c
    } else {
        let mut c = Command::new(npm);
        c.args(["install", "-g", pkg]);
        c
    };
    apply_proxy_env(&mut cmd, proxy_url);
    run_captured(cmd)
}

fn run_uv_or_pip_install(pkg: &str, proxy_url: Option<&str>) -> Result<(bool, i32, String), CoreError> {
    if let Some(uv) = find_uv_exe() {
        let mut cmd = Command::new(uv);
        cmd.args(["tool", "install", "--upgrade", pkg]);
        apply_proxy_env(&mut cmd, proxy_url);
        return run_captured(cmd);
    }

    let path_val = env::var("PATH").unwrap_or_default();
    let extras = extra_search_dirs();
    let python = find_in_path_list(&["python.exe", "py.exe"], &path_val, &extras).ok_or_else(|| {
        CoreError::BinaryNotFound(
            "Не найдены uv и Python. Сначала установите «uv (Python Tool Manager)» в разделе Установщик.".to_string(),
        )
    })?;
    let mut cmd = Command::new(python);
    cmd.args(["-m", "pip", "install", "--upgrade", pkg]);
    apply_proxy_env(&mut cmd, proxy_url);
    run_captured(cmd)
}

pub fn install_tool(
    cfg: &AppConfig,
    id: &str,
    proxy_url: Option<&str>,
) -> Result<InstallRunResult, CoreError> {
    let spec = CATALOG
        .iter()
        .find(|s| s.id == id.trim())
        .ok_or_else(|| CoreError::Config(format!("Неизвестный пакет '{id}'")))?;

    let (ok, exit_code, log) = match spec.strategy {
        InstallStrategy::Winget { id: winget_id, npm_fallback } => {
            match run_winget_install(winget_id, proxy_url) {
                Ok(res) if res.0 => res,
                Ok(res) => {
                    if let Some(npm_pkg) = npm_fallback {
                        let npm_res = run_npm_install(npm_pkg, proxy_url)?;
                        (
                            npm_res.0,
                            npm_res.1,
                            format!("winget exit {}:\n{}\n\n--- npm fallback ---\n{}", res.1, res.2, npm_res.2),
                        )
                    } else {
                        res
                    }
                }
                Err(e) => {
                    if let Some(npm_pkg) = npm_fallback {
                        run_npm_install(npm_pkg, proxy_url)?
                    } else {
                        return Err(e);
                    }
                }
            }
        }
        InstallStrategy::Npm(pkg) => run_npm_install(pkg, proxy_url)?,
        InstallStrategy::UvOrPip(pkg) => run_uv_or_pip_install(pkg, proxy_url)?,
        InstallStrategy::WebsiteOnly => {
            return Err(CoreError::Config(format!(
                "{} скачивается с официального сайта: {}",
                spec.name, spec.website_url
            )));
        }
    };

    let detected = detect_tool_path(spec, cfg).map(|p| p.to_string_lossy().to_string());
    let summary_log = if log.chars().count() > 6000 {
        let tail: String = log.chars().rev().take(6000).collect();
        tail.chars().rev().collect()
    } else {
        log
    };

    Ok(InstallRunResult {
        id: spec.id.to_string(),
        name: spec.name.to_string(),
        ok,
        exit_code,
        log: summary_log,
        detected_path: detected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn catalog_has_unique_ids_and_bilingual_text() {
        let mut seen = HashSet::new();
        for item in CATALOG {
            assert!(seen.insert(item.id), "duplicate id {}", item.id);
            assert!(!item.description_ru.trim().is_empty());
            assert!(!item.description_en.trim().is_empty());
            assert!(item.website_url.starts_with("https://"));
        }
        assert!(seen.contains("antigravity"));
        assert!(seen.contains("claude_code"));
        assert!(seen.contains("codex"));
        assert!(seen.contains("gemini_cli"));
    }

    #[test]
    fn scan_runs_without_panic() {
        let cfg = AppConfig::default();
        let items = scan_installable_tools(&cfg);
        assert_eq!(items.len(), CATALOG.len());
    }

    #[test]
    fn find_in_path_list_discovers_temp_binary() {
        let dir = env::temp_dir().join(format!("antipod_inst_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let fake = dir.join("fake-agent.cmd");
        let _ = std::fs::write(&fake, "@echo ok\r\n");

        let found = find_in_path_list(&["fake-agent.cmd"], "", &[dir.clone()]);
        assert_eq!(found, Some(fake));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
