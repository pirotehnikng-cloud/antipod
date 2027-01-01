use std::env;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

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
    pub direct_url: Option<String>,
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

#[derive(Debug, Clone, Serialize, Default)]
pub struct InstallProgress {
    pub active: bool,
    pub id: String,
    pub name: String,
    pub stage: String,
    pub percent: Option<u8>,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub speed_bps: u64,
    pub elapsed_secs: u64,
    pub message: String,
}

#[derive(Clone, Copy)]
enum DirectFallback {
    Exe {
        url: &'static str,
        file_name: &'static str,
    },
    Msi {
        url: &'static str,
        file_name: &'static str,
    },
    ZipToLocalBin {
        url: &'static str,
        exe_name: &'static str,
    },
    BinaryToLocalBin {
        url: &'static str,
        exe_name: &'static str,
    },
}

#[derive(Clone, Copy)]
enum InstallStrategy {
    Winget {
        id: &'static str,
        npm_fallback: Option<&'static str>,
        direct_fallback: Option<DirectFallback>,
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
            direct_fallback: Some(DirectFallback::Exe {
                url: "https://storage.googleapis.com/antigravity-public/antigravity-hub/2.43.1-4643048328658944/windows-x64/Antigravity-x64.exe",
                file_name: "Antigravity-x64.exe",
            }),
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
            direct_fallback: Some(DirectFallback::Exe {
                url: "https://downloads.cursor.com/production/7dd8d6c50e5b31703f6680c0f888041fe403ee92/win32/x64/user-setup/CursorUserSetup-x64-3.37.9.exe",
                file_name: "CursorUserSetup-x64.exe",
            }),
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
            direct_fallback: Some(DirectFallback::Exe {
                url: "https://prod.download.desktop.kiro.dev/releases/stable/win32-x64/signed/1.7.124/kiro-ide-1.7.124-stable-win32-x64.exe",
                file_name: "KiroSetup-x64.exe",
            }),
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
            direct_fallback: Some(DirectFallback::Exe {
                url: "https://code.visualstudio.com/sha/download?build=stable&os=win32-x64-user",
                file_name: "VSCodeUserSetup-x64.exe",
            }),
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
            direct_fallback: Some(DirectFallback::BinaryToLocalBin {
                url: "https://downloads.claude.ai/claude-code-releases/2.1.356/win32-x64/claude.exe",
                exe_name: "claude.exe",
            }),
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
            direct_fallback: Some(DirectFallback::ZipToLocalBin {
                url: "https://github.com/anomalyco/opencode/releases/latest/download/opencode-windows-x64.zip",
                exe_name: "opencode.exe",
            }),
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
            direct_fallback: Some(DirectFallback::ZipToLocalBin {
                url: "https://github.com/aaif-goose/goose/releases/latest/download/goose-x86_64-pc-windows-msvc.zip",
                exe_name: "goose.exe",
            }),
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
            direct_fallback: Some(DirectFallback::Exe {
                url: "https://ollama.com/download/OllamaSetup.exe",
                file_name: "OllamaSetup.exe",
            }),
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
            direct_fallback: Some(DirectFallback::Exe {
                url: "https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/Git-2.56.1.2-64-bit.exe",
                file_name: "Git-64-bit.exe",
            }),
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
            direct_fallback: Some(DirectFallback::Msi {
                url: "https://nodejs.org/dist/v26.15.1/node-v26.15.1-x64.msi",
                file_name: "node-lts-x64.msi",
            }),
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
            direct_fallback: Some(DirectFallback::ZipToLocalBin {
                url: "https://github.com/astral-sh/uv/releases/download/0.14.0/uv-x86_64-pc-windows-msvc.zip",
                exe_name: "uv.exe",
            }),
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
        dirs.push(local_pb.join("Microsoft").join("WindowsApps"));
    }
    dirs
}

fn path_exists_or_alias(p: &Path) -> bool {
    if p.is_file() {
        return true;
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(meta) = std::fs::symlink_metadata(p) {
            return !meta.is_dir();
        }
    }
    false
}

fn find_in_path_list(binaries: &[&str], path_val: &str, extra_dirs: &[PathBuf]) -> Option<PathBuf> {
    for dir in env::split_paths(path_val).chain(extra_dirs.iter().cloned()) {
        let dir_lower = dir.to_string_lossy().to_ascii_lowercase();
        let is_windows_apps = dir_lower.ends_with("\\windowsapps") || dir_lower.ends_with("/windowsapps");
        for bin in binaries {
            let cand = dir.join(bin);
            if is_windows_apps {
                // Skip dummy Store stub for python.exe/python3.exe while allowing real Store aliases like winget.exe
                if bin.eq_ignore_ascii_case("winget.exe") && path_exists_or_alias(&cand) {
                    return Some(cand);
                }
                continue;
            }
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
                direct_url: match spec.strategy {
                    InstallStrategy::Winget { direct_fallback: Some(fb), .. } => Some(
                        match fb {
                            DirectFallback::Exe { url, .. }
                            | DirectFallback::Msi { url, .. }
                            | DirectFallback::ZipToLocalBin { url, .. }
                            | DirectFallback::BinaryToLocalBin { url, .. } => (*url).to_string(),
                        }
                    ),
                    _ => None,
                },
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
    } else {
        for key in [
            "HTTP_PROXY",
            "HTTPS_PROXY",
            "ALL_PROXY",
            "http_proxy",
            "https_proxy",
            "all_proxy",
            "npm_config_proxy",
            "npm_config_https_proxy",
        ] {
            cmd.env_remove(key);
        }
    }
}

fn update_progress(
    progress: Option<&Arc<Mutex<InstallProgress>>>,
    started: Instant,
    f: impl FnOnce(&mut InstallProgress),
) {
    if let Some(arc) = progress {
        if let Ok(mut guard) = arc.lock() {
            guard.elapsed_secs = started.elapsed().as_secs();
            f(&mut guard);
        }
    }
}

fn extract_percent_token(line: &str) -> Option<u8> {
    for tok in line.split_whitespace() {
        let trimmed = tok.trim_end_matches('%');
        if tok.ends_with('%') {
            if let Ok(val) = trimmed.parse::<u8>() {
                if val <= 100 {
                    return Some(val);
                }
            }
        }
    }
    None
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct ParsedDownloadHeaders {
    status_code: Option<u16>,
    total_bytes: Option<u64>,
}

fn parse_download_headers(raw_headers: &str, resumed_from: u64) -> ParsedDownloadHeaders {
    let normalized = raw_headers.replace("\r\n", "\n");
    let last_block = normalized
        .split("\n\n")
        .filter(|blk| {
            let trimmed = blk.trim();
            if !trimmed.starts_with("HTTP/") {
                return false;
            }
            let first_line = trimmed.lines().next().unwrap_or("");
            if first_line.to_ascii_lowercase().contains("connection established") {
                return false;
            }
            let code = first_line
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse::<u16>().ok());
            !matches!(code, Some(300..=399))
        })
        .last()
        .unwrap_or(&normalized);

    let status_code = last_block
        .trim()
        .lines()
        .next()
        .and_then(|first| first.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok());

    let mut content_range_total = None;
    let mut content_length = None;

    for line in last_block.lines() {
        if let Some((k, rhs)) = line.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = rhs.trim();
            if key == "content-range" {
                if let Some((_, total_str)) = val.rsplit_once('/') {
                    if let Ok(total) = total_str.trim().parse::<u64>() {
                        if total > 0 {
                            content_range_total = Some(total);
                        }
                    }
                }
            } else if key == "content-length" {
                if let Ok(len) = val.parse::<u64>() {
                    if len > 0 {
                        content_length = Some(len);
                    }
                }
            }
        }
    }

    let total_bytes = if let Some(total) = content_range_total {
        Some(total)
    } else if let Some(len) = content_length {
        if status_code == Some(206) {
            Some(resumed_from.saturating_add(len))
        } else {
            Some(len)
        }
    } else {
        None
    };

    ParsedDownloadHeaders {
        status_code,
        total_bytes,
    }
}

fn spawn_pipe_collector<R: Read + Send + 'static>(
    mut reader: R,
    progress: Option<Arc<Mutex<InstallProgress>>>,
    started: Instant,
) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut all = Vec::new();
        let mut buf = [0u8; 2048];
        let mut tail = String::new();
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            all.extend_from_slice(&buf[..n]);
            let chunk = String::from_utf8_lossy(&buf[..n]);
            tail.push_str(&chunk);
            if let Some(last_line) = tail
                .split(['\n', '\r'])
                .map(str::trim)
                .filter(|s| s.chars().count() > 2 && !s.chars().all(|c| "-\\|/█░▓▒ ".contains(c)))
                .last()
            {
                let line_clean: String = last_line.chars().take(110).collect();
                let pct = extract_percent_token(&line_clean);
                update_progress(progress.as_ref(), started, |p| {
                    p.message = line_clean;
                    if let Some(v) = pct {
                        p.percent = Some(v);
                    }
                });
            }
            if tail.len() > 4096 {
                let mut keep_from = tail.len().saturating_sub(1024);
                while keep_from < tail.len() && !tail.is_char_boundary(keep_from) {
                    keep_from += 1;
                }
                tail = tail[keep_from..].to_string();
            }
        }
        String::from_utf8_lossy(&all).trim().to_string()
    })
}

fn run_captured_with_progress(
    mut cmd: Command,
    stage: &str,
    initial_msg: &str,
    progress: Option<&Arc<Mutex<InstallProgress>>>,
    started: Instant,
) -> Result<(bool, i32, String), CoreError> {
    update_progress(progress, started, |p| {
        p.stage = stage.to_string();
        p.percent = None;
        p.speed_bps = 0;
        p.message = initial_msg.to_string();
    });

    configure_hidden_windows(&mut cmd);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd
        .spawn()
        .map_err(|e| CoreError::Process(format!("Не удалось запустить установщик: {e}")))?;

    let out_handle = child
        .stdout
        .take()
        .map(|s| spawn_pipe_collector(s, progress.cloned(), started));
    let err_handle = child
        .stderr
        .take()
        .map(|s| spawn_pipe_collector(s, progress.cloned(), started));

    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                update_progress(progress, started, |_| {});
                thread::sleep(Duration::from_millis(250));
            }
            Err(e) => {
                return Err(CoreError::Process(format!(
                    "Ошибка ожидания установщика: {e}"
                )));
            }
        }
    };

    let stdout = out_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    let stderr = err_handle
        .and_then(|h| h.join().ok())
        .unwrap_or_default();
    let code = status.code().unwrap_or(if status.success() { 0 } else { 1 });
    let combined = match (stdout.is_empty(), stderr.is_empty()) {
        (true, true) => String::new(),
        (false, true) => stdout,
        (true, false) => stderr,
        (false, false) => format!("{stdout}\n{stderr}"),
    };
    Ok((status.success(), code, combined))
}

fn find_winget_exe() -> Option<PathBuf> {
    if let Ok(pf) = env::var("ProgramFiles") {
        let winapps = PathBuf::from(pf).join("WindowsApps");
        if let Ok(entries) = std::fs::read_dir(winapps) {
            for entry in entries.flatten() {
                let dir_name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if dir_name.starts_with("microsoft.desktopappinstaller_") {
                    let real_wg = entry.path().join("winget.exe");
                    if real_wg.is_file() {
                        return Some(real_wg);
                    }
                }
            }
        }
    }
    if let Ok(local) = env::var("LOCALAPPDATA") {
        let alias = PathBuf::from(local)
            .join("Microsoft")
            .join("WindowsApps")
            .join("winget.exe");
        if path_exists_or_alias(&alias) {
            return Some(alias);
        }
    }
    let path_val = env::var("PATH").unwrap_or_default();
    let extras = extra_search_dirs();
    if let Some(found) = find_in_path_list(&["winget.exe"], &path_val, &extras) {
        return Some(found);
    }
    let mut probe = Command::new("winget");
    probe.arg("--version");
    configure_hidden_windows(&mut probe);
    if probe.output().map(|o| o.status.success()).unwrap_or(false) {
        return Some(PathBuf::from("winget"));
    }
    None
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

fn winget_output_is_already_installed(exit_code: i32, log: &str) -> bool {
    if matches!(exit_code, -1978335189 | -1978335135 | -1978335212) {
        return true;
    }
    let low = log.to_ascii_lowercase();
    low.contains("already installed")
        || low.contains("no available upgrade found")
        || low.contains("no newer package versions")
        || low.contains("не найдено применимых обновлений")
        || low.contains("найден уже установленный пакет")
        || low.contains("более новых версий")
        || low.contains("уже установлен")
}

fn run_winget_install(
    package_id: &str,
    proxy_url: Option<&str>,
    prefer_upgrade: bool,
    progress: Option<&Arc<Mutex<InstallProgress>>>,
    started: Instant,
) -> Result<(bool, i32, String), CoreError> {
    let winget = find_winget_exe().ok_or_else(|| {
        CoreError::BinaryNotFound(
            "Менеджер пакетов winget не найден в Windows (установите App Installer из Microsoft Store).".to_string(),
        )
    })?;
    let mut cmd = Command::new(winget);
    cmd.args([
        if prefer_upgrade { "upgrade" } else { "install" },
        "--id",
        package_id,
        "-e",
        "--accept-source-agreements",
        "--accept-package-agreements",
        "--disable-interactivity",
    ]);
    if let Some(px) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        cmd.args(["--proxy", px]);
    }
    apply_proxy_env(&mut cmd, proxy_url);
    let action_msg = if prefer_upgrade {
        format!("Запуск winget upgrade {package_id}...")
    } else {
        format!("Запуск winget install {package_id}...")
    };
    let (ok, code, log) =
        run_captured_with_progress(cmd, "winget", &action_msg, progress, started)?;
    let normalized_ok = ok || winget_output_is_already_installed(code, &log);
    Ok((normalized_ok, if normalized_ok { 0 } else { code }, log))
}

fn curl_download_to(
    url: &str,
    dest: &Path,
    proxy_url: Option<&str>,
    progress: Option<&Arc<Mutex<InstallProgress>>>,
    started: Instant,
) -> Result<String, CoreError> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file_label = dest
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("installer");
    let part_path = PathBuf::from(format!("{}.part", dest.display()));
    let headers_path = PathBuf::from(format!("{}.headers.tmp", dest.display()));
    let _ = std::fs::remove_file(&headers_path);

    const MAX_ATTEMPTS: usize = 4;
    let mut last_log = String::new();
    let mut last_code: i32 = 1;

    for attempt in 1..=MAX_ATTEMPTS {
        let _ = std::fs::remove_file(&headers_path);
        let initial_bytes = std::fs::metadata(&part_path).map(|m| m.len()).unwrap_or(0);

        update_progress(progress, started, |p| {
            p.stage = "downloading".to_string();
            p.downloaded_bytes = initial_bytes;
            p.total_bytes = None;
            p.percent = None;
            p.speed_bps = 0;
            p.message = if attempt == 1 {
                format!("Подключение к {file_label}...")
            } else {
                format!("Повтор загрузки {file_label} (попытка {attempt}/{MAX_ATTEMPTS})...")
            };
        });

        let mut cmd = Command::new("curl");
        cmd.args(["-fsSL", "--ssl-no-revoke"]);
        if initial_bytes > 0 {
            cmd.args(["-C", "-"]);
        }
        cmd.args([
            "--connect-timeout",
            "25",
            "--speed-limit",
            "512",
            "--speed-time",
            "90",
            "-D",
        ]);
        cmd.arg(&headers_path);
        if let Some(px) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
            cmd.args(["--proxy", px]);
        } else {
            cmd.args(["--noproxy", "*"]);
        }
        apply_proxy_env(&mut cmd, proxy_url);
        cmd.arg(url).arg("-o").arg(&part_path);

        configure_hidden_windows(&mut cmd);
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd
            .spawn()
            .map_err(|e| CoreError::Process(format!("Не удалось запустить curl: {e}")))?;

        let err_handle = child
            .stderr
            .take()
            .map(|s| spawn_pipe_collector(s, None, started));
        let out_handle = child
            .stdout
            .take()
            .map(|s| spawn_pipe_collector(s, None, started));

        let mut last_bytes = initial_bytes;
        let mut last_tick = Instant::now();
        let mut hdr = ParsedDownloadHeaders::default();
        let mut reset_and_retry = false;

        let status = loop {
            if hdr.total_bytes.is_none() || hdr.status_code.is_none() {
                if let Ok(raw_hdr) = std::fs::read_to_string(&headers_path) {
                    hdr = parse_download_headers(&raw_hdr, initial_bytes);
                }
            }
            let cur_bytes = std::fs::metadata(&part_path)
                .map(|m| m.len())
                .unwrap_or(initial_bytes);

            if initial_bytes > 0 && hdr.status_code == Some(200) {
                // Server ignored Range and restarted from byte 0: wipe partial file instead of appending/corrupting.
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(&part_path);
                reset_and_retry = true;
                break None;
            }
            if let Some(t) = hdr.total_bytes.filter(|v| *v > 0) {
                if cur_bytes > t {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = std::fs::remove_file(&part_path);
                    reset_and_retry = true;
                    break None;
                }
            }

            let dt = last_tick.elapsed().as_secs_f64();
            if dt >= 0.35 {
                let delta = cur_bytes.saturating_sub(last_bytes);
                let speed = ((delta as f64) / dt).max(0.0) as u64;
                last_bytes = cur_bytes;
                last_tick = Instant::now();
                let pct = hdr
                    .total_bytes
                    .filter(|t| *t > 0)
                    .map(|t| ((cur_bytes.min(t).saturating_mul(100)) / t) as u8);
                update_progress(progress, started, |p| {
                    p.stage = "downloading".to_string();
                    p.downloaded_bytes = cur_bytes;
                    p.total_bytes = hdr.total_bytes;
                    p.percent = pct;
                    p.speed_bps = speed;
                    p.message = format!("Скачивание {file_label}");
                });
            }

            match child.try_wait() {
                Ok(Some(st)) => break Some(st),
                Ok(None) => thread::sleep(Duration::from_millis(250)),
                Err(e) => {
                    let _ = std::fs::remove_file(&headers_path);
                    return Err(CoreError::Process(format!("Ошибка ожидания curl: {e}")));
                }
            }
        };

        if let Ok(raw_hdr) = std::fs::read_to_string(&headers_path) {
            hdr = parse_download_headers(&raw_hdr, initial_bytes);
        }
        let _ = std::fs::remove_file(&headers_path);
        let stderr = err_handle.and_then(|h| h.join().ok()).unwrap_or_default();
        let stdout = out_handle.and_then(|h| h.join().ok()).unwrap_or_default();
        last_log = if stderr.is_empty() { stdout } else { stderr };

        if reset_and_retry {
            if attempt < MAX_ATTEMPTS {
                thread::sleep(Duration::from_millis(600));
                continue;
            }
            return Err(CoreError::Process(format!(
                "Ошибка скачивания {url}: файл превысил ожидаемый размер или сервер не поддерживает докачку."
            )));
        }

        let Some(status) = status else {
            if attempt < MAX_ATTEMPTS {
                continue;
            }
            break;
        };
        last_code = status.code().unwrap_or(if status.success() { 0 } else { 1 });

        if status.success() {
            if initial_bytes > 0 && hdr.status_code == Some(200) {
                let _ = std::fs::remove_file(&part_path);
                if attempt < MAX_ATTEMPTS {
                    thread::sleep(Duration::from_millis(600));
                    continue;
                }
                return Err(CoreError::Process(format!(
                    "Ошибка скачивания {url}: сервер не поддержал докачку (вернул 200 OK)."
                )));
            }
            let final_bytes = std::fs::metadata(&part_path).map(|m| m.len()).unwrap_or(0);
            if let Some(expected) = hdr.total_bytes.filter(|v| *v > 0) {
                if final_bytes != expected {
                    let _ = std::fs::remove_file(&part_path);
                    last_log = format!(
                        "Несовпадение размера файла ({final_bytes} != {expected} байт)."
                    );
                    if attempt < MAX_ATTEMPTS {
                        thread::sleep(Duration::from_millis(1000));
                        continue;
                    }
                    return Err(CoreError::Process(format!(
                        "Ошибка скачивания {url}: {last_log}"
                    )));
                }
            }
            if dest.exists() {
                let _ = std::fs::remove_file(dest);
            }
            if std::fs::rename(&part_path, dest).is_err() {
                std::fs::copy(&part_path, dest)?;
                let _ = std::fs::remove_file(&part_path);
            }
            return Ok(last_log);
        }

        if matches!(last_code, 33 | 36) || (initial_bytes > 0 && hdr.status_code == Some(200)) {
            let _ = std::fs::remove_file(&part_path);
        }
        let retryable = matches!(last_code, 7 | 18 | 28 | 33 | 35 | 36 | 52 | 55 | 56 | 92);
        if attempt < MAX_ATTEMPTS && retryable {
            thread::sleep(Duration::from_millis(1500));
            continue;
        }
        break;
    }

    let has_proxy = !proxy_url.map(str::trim).unwrap_or("").is_empty();
    let tip = if matches!(last_code, 7 | 28 | 35 | 56) {
        if has_proxy {
            " Совет: выбранный прокси не передаёт данные — выберите «Скачивать напрямую (без прокси)», другой прокси или кнопку «Файл ↗» для загрузки через браузер."
        } else {
            " Совет: CDN режет скорость напрямую — выберите быстрый прокси из списка сверху или нажмите «Файл ↗» для загрузки через браузер."
        }
    } else {
        ""
    };
    Err(CoreError::Process(format!(
        "Ошибка скачивания {url} (код {last_code}): {last_log}{tip}"
    )))
}

fn local_bin_dir() -> Result<PathBuf, CoreError> {
    let profile = env::var("USERPROFILE")
        .map_err(|_| CoreError::Config("USERPROFILE не задан".to_string()))?;
    let dir = PathBuf::from(profile).join(".local").join("bin");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn run_direct_fallback(
    fb: DirectFallback,
    proxy_url: Option<&str>,
    progress: Option<&Arc<Mutex<InstallProgress>>>,
    started: Instant,
) -> Result<(bool, i32, String), CoreError> {
    let stage = env::temp_dir().join("antipod_inst_cache");
    let _ = std::fs::create_dir_all(&stage);
    match fb {
        DirectFallback::Exe { url, file_name } => {
            let exe_path = stage.join(file_name);
            let dl_log = curl_download_to(url, &exe_path, proxy_url, progress, started)?;
            let mut cmd = Command::new(&exe_path);
            cmd.args(["/SILENT", "/NORESTART"]);
            let (ok, code, run_log) = run_captured_with_progress(
                cmd,
                "installing",
                &format!("Установка {file_name}..."),
                progress,
                started,
            )?;
            if !ok {
                let interactive = Command::new(&exe_path);
                let (ok2, code2, log2) = run_captured_with_progress(
                    interactive,
                    "installing",
                    &format!("Ожидание мастера установки {file_name}..."),
                    progress,
                    started,
                )?;
                return Ok((ok2, code2, format!("Direct download OK ({file_name})\n{dl_log}\n{run_log}\n{log2}")));
            }
            Ok((true, 0, format!("Установлено напрямую ({file_name})\n{dl_log}\n{run_log}")))
        }
        DirectFallback::Msi { url, file_name } => {
            let msi_path = stage.join(file_name);
            let dl_log = curl_download_to(url, &msi_path, proxy_url, progress, started)?;
            let mut cmd = Command::new("msiexec");
            cmd.arg("/i").arg(&msi_path).arg("/passive").arg("/norestart");
            let (ok, code, run_log) = run_captured_with_progress(
                cmd,
                "installing",
                &format!("Установка MSI {file_name}..."),
                progress,
                started,
            )?;
            Ok((ok, code, format!("MSI ({file_name})\n{dl_log}\n{run_log}")))
        }
        DirectFallback::BinaryToLocalBin { url, exe_name } => {
            let bin_dir = local_bin_dir()?;
            let target = bin_dir.join(exe_name);
            let dl_log = curl_download_to(url, &target, proxy_url, progress, started)?;
            Ok((
                target.is_file(),
                0,
                format!("Скачан бинарник в {}\n{dl_log}", target.display()),
            ))
        }
        DirectFallback::ZipToLocalBin { url, exe_name } => {
            let zip_path = stage.join("pkg.zip");
            let extract_dir = stage.join("unzipped");
            let dl_log = curl_download_to(url, &zip_path, proxy_url, progress, started)?;
            let _ = std::fs::create_dir_all(&extract_dir);
            let bin_dir = local_bin_dir()?;
            let ps_esc = |s: &Path| s.to_string_lossy().replace('\'', "''");
            let script = format!(
                "$ErrorActionPreference = 'Stop'; \
                 Expand-Archive -Path '{}' -DestinationPath '{}' -Force; \
                 $f = Get-ChildItem -Path '{}' -Filter '{}' -Recurse | Select-Object -First 1; \
                 if (-not $f) {{ throw 'Не найден файл {} в архиве' }}; \
                 Copy-Item -Path $f.FullName -Destination '{}' -Force",
                ps_esc(&zip_path),
                ps_esc(&extract_dir),
                ps_esc(&extract_dir),
                exe_name,
                exe_name,
                ps_esc(&bin_dir.join(exe_name)),
            );
            let mut cmd = Command::new("powershell");
            cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script]);
            let (ok, code, run_log) = run_captured_with_progress(
                cmd,
                "extracting",
                &format!("Распаковка {exe_name}..."),
                progress,
                started,
            )?;
            Ok((
                ok,
                code,
                format!("Распакован в {}\n{dl_log}\n{run_log}", bin_dir.join(exe_name).display()),
            ))
        }
    }
}

fn run_npm_install(
    pkg: &str,
    proxy_url: Option<&str>,
    progress: Option<&Arc<Mutex<InstallProgress>>>,
    started: Instant,
) -> Result<(bool, i32, String), CoreError> {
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
    run_captured_with_progress(
        cmd,
        "installing",
        &format!("npm install -g {pkg}..."),
        progress,
        started,
    )
}

fn run_uv_or_pip_install(
    pkg: &str,
    proxy_url: Option<&str>,
    progress: Option<&Arc<Mutex<InstallProgress>>>,
    started: Instant,
) -> Result<(bool, i32, String), CoreError> {
    if let Some(uv) = find_uv_exe() {
        let mut cmd = Command::new(uv);
        cmd.args(["tool", "install", "--upgrade", pkg]);
        apply_proxy_env(&mut cmd, proxy_url);
        return run_captured_with_progress(
            cmd,
            "installing",
            &format!("uv tool install {pkg}..."),
            progress,
            started,
        );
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
    run_captured_with_progress(
        cmd,
        "installing",
        &format!("pip install {pkg}..."),
        progress,
        started,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_winget_with_fallbacks(
    winget_id: &str,
    npm_fallback: Option<&'static str>,
    direct_fallback: Option<DirectFallback>,
    proxy_url: Option<&str>,
    prefer_upgrade: bool,
    progress: Option<&Arc<Mutex<InstallProgress>>>,
    started: Instant,
) -> Result<(bool, i32, String), CoreError> {
    let primary_note = match run_winget_install(
        winget_id,
        proxy_url,
        prefer_upgrade,
        progress,
        started,
    ) {
        Ok(res) if res.0 => return Ok(res),
        Ok(res) => format!("winget (exit {}): {}", res.1, res.2),
        Err(CoreError::BinaryNotFound(_)) => "winget не установлен -> прямая загрузка".to_string(),
        Err(e) => format!("winget: {e}"),
    };

    let mut notes = vec![primary_note];
    if let Some(npm_pkg) = npm_fallback {
        match run_npm_install(npm_pkg, proxy_url, progress, started) {
            Ok(res) if res.0 => {
                notes.push(format!("npm fallback OK:\n{}", res.2));
                return Ok((true, 0, notes.join("\n\n")));
            }
            Ok(res) => notes.push(format!("npm (exit {}): {}", res.1, res.2)),
            Err(e) => notes.push(format!("npm: {e}")),
        }
    }

    if let Some(fb) = direct_fallback {
        match run_direct_fallback(fb, proxy_url, progress, started) {
            Ok(res) => {
                notes.push(format!("direct download:\n{}", res.2));
                return Ok((res.0, res.1, notes.join("\n\n")));
            }
            Err(e) => notes.push(e.to_string()),
        }
    }

    Err(CoreError::Process(notes.join("\n\n")))
}

pub fn install_tool(
    cfg: &AppConfig,
    id: &str,
    proxy_url: Option<&str>,
) -> Result<InstallRunResult, CoreError> {
    install_tool_with_progress(cfg, id, proxy_url, None)
}

pub fn install_tool_with_progress(
    cfg: &AppConfig,
    id: &str,
    proxy_url: Option<&str>,
    progress: Option<&Arc<Mutex<InstallProgress>>>,
) -> Result<InstallRunResult, CoreError> {
    let spec = CATALOG
        .iter()
        .find(|s| s.id == id.trim())
        .ok_or_else(|| CoreError::Config(format!("Неизвестный пакет '{id}'")))?;

    let started = Instant::now();
    update_progress(progress, started, |p| {
        p.active = true;
        p.id = spec.id.to_string();
        p.name = spec.name.to_string();
        p.stage = "preparing".to_string();
        p.percent = None;
        p.downloaded_bytes = 0;
        p.total_bytes = None;
        p.speed_bps = 0;
        p.message = format!("Подготовка установки {}...", spec.name);
    });

    let already_installed = detect_tool_path(spec, cfg).is_some();
    let result = match spec.strategy {
        InstallStrategy::Winget {
            id: winget_id,
            npm_fallback,
            direct_fallback,
        } => run_winget_with_fallbacks(
            winget_id,
            npm_fallback,
            direct_fallback,
            proxy_url,
            already_installed,
            progress,
            started,
        ),
        InstallStrategy::Npm(pkg) => run_npm_install(pkg, proxy_url, progress, started),
        InstallStrategy::UvOrPip(pkg) => run_uv_or_pip_install(pkg, proxy_url, progress, started),
        InstallStrategy::WebsiteOnly => Err(CoreError::Config(format!(
            "{} скачивается с официального сайта: {}",
            spec.name, spec.website_url
        ))),
    };

    let (ok, exit_code, log) = match result {
        Ok(val) => val,
        Err(e) => {
            update_progress(progress, started, |p| {
                p.active = false;
                p.stage = "error".to_string();
                p.speed_bps = 0;
                p.message = e.to_string();
            });
            return Err(e);
        }
    };

    update_progress(progress, started, |p| {
        p.active = false;
        p.stage = if ok { "done".to_string() } else { "error".to_string() };
        if ok {
            p.percent = Some(100);
        }
        p.speed_bps = 0;
        p.message = if ok {
            format!("{} установлен", spec.name)
        } else {
            format!("Ошибка установки (код {exit_code})")
        };
    });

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

    #[test]
    fn winget_already_installed_helper_works() {
        assert!(winget_output_is_already_installed(-1978335189, ""));
        assert!(winget_output_is_already_installed(1, "No available upgrade found."));
        assert!(!winget_output_is_already_installed(1, "Network error"));
    }

    #[test]
    fn header_parser_and_percent_extractor_work() {
        let hdr = "HTTP/1.0 200 Connection established\r\n\r\nHTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n";
        assert_eq!(
            parse_download_headers(hdr, 500),
            ParsedDownloadHeaders {
                status_code: Some(200),
                total_bytes: Some(1000),
            }
        );

        let range_hdr = "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 500-999/2000\r\n\r\n";
        assert_eq!(
            parse_download_headers(range_hdr, 500),
            ParsedDownloadHeaders {
                status_code: Some(206),
                total_bytes: Some(2000),
            }
        );

        assert_eq!(extract_percent_token("Downloading 42% done"), Some(42));
        assert_eq!(extract_percent_token("No pct"), None);
    }
}
