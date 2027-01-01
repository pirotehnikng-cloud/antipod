export type UiLang = "ru" | "en";

export function detectBrowserLocaleLang(): UiLang {
  if (typeof navigator !== "undefined") {
    const raw = (navigator.language || "").toLowerCase();
    if (raw.startsWith("ru")) return "ru";
  }
  return "en";
}

export function tr(lang: UiLang, ru: string, en: string): string {
  return lang === "en" ? en : ru;
}

export function permLabel(lang: UiLang, perm: string): string {
  if (lang === "ru") return perm;
  switch (perm) {
    case "Файлы":
      return "Files";
    case "Сеть":
      return "Network";
    case "Терминал":
      return "Terminal";
    case "API-ключ":
      return "API Key";
    default:
      return perm;
  }
}

export function roleTagLabel(lang: UiLang, role: string): string {
  if (lang === "ru") {
    if (role === "arch") return "Архитектура";
    if (role === "review") return "Ревью";
    return "Код";
  }
  if (role === "arch") return "Arch";
  if (role === "review") return "Review";
  return "Code";
}

export function formatRelativeTimeLang(
  ts: number | null,
  lang: UiLang
): string {
  if (!ts || ts <= 0) return lang === "en" ? "no history" : "нет истории";
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - ts);
  if (diff < 60) return lang === "en" ? "just now" : "только что";
  if (diff < 3600) {
    const m = Math.floor(diff / 60);
    return lang === "en" ? `${m}m ago` : `${m}м назад`;
  }
  if (diff < 86400) {
    const h = Math.floor(diff / 3600);
    return lang === "en" ? `${h}h ago` : `${h}ч назад`;
  }
  const d = Math.floor(diff / 86400);
  return lang === "en" ? `${d}d ago` : `${d}д назад`;
}

const STORE_EN_OVERRIDES: Record<
  string,
  { name: string; summary: string; description: string }
> = {
  "senior-code-review": {
    name: "Senior Code Review",
    summary:
      "Deep review for bugs, architecture, and regressions without unnecessary rewrites.",
    description:
      "Adds a step-by-step workflow for the agent: inspect logic bugs, race conditions, leaks, and duplication first, then apply minimal cohesive fixes checking edge cases.",
  },
  "youtube-shorts-script": {
    name: "YouTube Shorts Scriptwriter",
    summary:
      "Scripts for Shorts: 2-sec hook, retention pacing, visual beats, and CTA.",
    description:
      "Structures vertical short-form video scripts for high completion rates: strong opening hook, 2–3s beat pacing, scene prompts, and captions.",
  },
  "safe-git-release": {
    name: "Safe Git Release",
    summary:
      "Checklist for commit, tag, CHANGELOG sync, and CI verification before release.",
    description:
      "Ensures the agent never commits .env/secrets, checks git status/diff, syncs Cargo.toml/CHANGELOG versions, and waits for green CI.",
  },
  "rust-tauri-debugger": {
    name: "Rust + Tauri v2 Debugger",
    summary:
      "Diagnostics for borrow checker, Tauri IPC commands, Cargo features, and Windows builds.",
    description:
      "Helps resolve Rust compiler errors (E0382/E0597/E0308), #[tauri::command] signatures, and React invoke bindings quickly.",
  },
  "compact-handoff": {
    name: "Compact Summary & Handoff",
    summary:
      "Compress long context into an exact snapshot without wasting extra tokens.",
    description:
      "Guides the agent to capture only Goal, modified files, verified facts, blockers, and next step for instant cross-account/cross-engine transfer.",
  },
  context7: {
    name: "Context7 Docs MCP",
    summary:
      "Up-to-date documentation and code examples for any library (Node/npx).",
    description:
      "Official Upstash MCP for querying current framework APIs and documentation without outdated hallucinations.",
  },
  github: {
    name: "GitHub MCP",
    summary: "Work with repositories, PRs, Issues, and Actions logs via API.",
    description:
      "Lets agents read Issues, Pull Requests, and GitHub build statuses directly via an access token.",
  },
  playwright: {
    name: "Playwright Browser MCP",
    summary:
      "Real browser automation for E2E tests, screenshots, and web workflows.",
    description:
      "Gives agents navigation, clicking, form-filling, and DOM inspection tools via Playwright.",
  },
  "antipod-memory": {
    name: "AntiPod Shared Memory",
    summary:
      "Shared SQLite FTS5 knowledge base across all isolated accounts and engines.",
    description:
      "Built-in AntiPod MCP server (AntiPod.exe --mcp-memory) exposing memory_save, memory_search, memory_list, memory_delete, task_*, file_locks, and project_brief_*.",
  },
};

export function localizeStoreItem<
  T extends { id: string; name: string; summary: string; description: string },
>(item: T, lang: UiLang): { name: string; summary: string; description: string } {
  if (lang === "en" && STORE_EN_OVERRIDES[item.id]) {
    return STORE_EN_OVERRIDES[item.id];
  }
  return {
    name: item.name,
    summary: item.summary,
    description: item.description,
  };
}

export const NAV_LABELS: Record<
  | "workspaces"
  | "engines"
  | "proxies"
  | "api_agent"
  | "team"
  | "memory"
  | "store"
  | "installer"
  | "activity"
  | "settings",
  { ru: string; en: string; tipRu: string; tipEn: string }
> = {
  workspaces: {
    ru: "Проекты",
    en: "Workspaces",
    tipRu: "Рабочие папки проектов, привязанные аккаунты и память",
    tipEn: "Project folders, bound accounts, and memory scopes",
  },
  engines: {
    ru: "Исполнители",
    en: "Engines",
    tipRu: "Аккаунты и движки (Antigravity, OpenCode, прокси, теги)",
    tipEn: "Accounts and AI engines (Antigravity, OpenCode, proxies, tags)",
  },
  proxies: {
    ru: "Прокси",
    en: "Proxies",
    tipRu: "Общий пул прокси: добавление, проверка и привязка к профилям",
    tipEn: "Shared proxy pool: add, batch-test, and bind to profiles",
  },
  api_agent: {
    ru: "API Агент",
    en: "API Agent",
    tipRu: "Встроенный AI-агент по API-ключам: DeepSeek, OpenRouter, акционные сайты, импорт providers.json и запуск в проекте",
    tipEn: "Built-in API key AI agent: DeepSeek, OpenRouter, promo sites, providers.json import, and project execution",
  },
  team: {
    ru: "Команда",
    en: "Team",
    tipRu: "Команда 2.0: слоты агентов, Kanban задач, граф Git Worktree и светофор файлов",
    tipEn: "Team 2.0: agent slots, Kanban queue, Worktree graph, and file lock guard",
  },
  memory: {
    ru: "Память",
    en: "Memory",
    tipRu: "SQLite FTS5 поиск по чатам, карточки antipod-memory и Эстафета",
    tipEn: "SQLite FTS5 chat search, antipod-memory cards, and Relay handoff",
  },
  store: {
    ru: "Store",
    en: "Store",
    tipRu: "Каталог скиллов (SKILL.md) и MCP-серверов",
    tipEn: "Catalog of SKILL.md workflows and MCP servers",
  },
  installer: {
    ru: "Установщик",
    en: "Installer",
    tipRu: "Установка Google Antigravity, Cursor, Claude Code, Codex, Gemini CLI, Ollama и Git в 1 клик (с выбором прокси)",
    tipEn: "1-click setup for Google Antigravity, Cursor, Claude Code, Codex, Gemini CLI, Ollama, and Git (with proxy support)",
  },
  activity: {
    ru: "Активность",
    en: "Activity",
    tipRu: "Статистика 5ч активности и журнал событий",
    tipEn: "5h activity stats and application event log",
  },
  settings: {
    ru: "Настройки",
    en: "Settings",
    tipRu: "Локализация IDE, MCP-память, Антидетект API, обновления и снимки",
    tipEn: "IDE patch, MCP memory, Antidetect API, updates, and config snapshots",
  },
};
