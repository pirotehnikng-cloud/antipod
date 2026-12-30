import { useEffect, useRef, useState, type FormEvent } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";

type LaunchMode = "ide" | "app";
type EngineKind =
  | "antigravity"
  | "opencode"
  | "claude_code"
  | "cursor"
  | "codex"
  | "custom_cli";
type V3Section =
  | "workspaces"
  | "engines"
  | "proxies"
  | "team"
  | "memory"
  | "store"
  | "activity"
  | "settings";
type EnginesViewMode = "grid" | "table";
type ProfileSort = "running" | "name" | "order";
type AntidetectProvider =
  | "mostlogin"
  | "adspower"
  | "dolphin"
  | "octo"
  | "gologin"
  | "bitbrowser"
  | "undetectable"
  | "linkensphere"
  | "multilogin";

interface ProxyPoolItem {
  id: string;
  name: string;
  url: string;
  masked: string;
  note: string | null;
}

interface WorkspaceEntry {
  id: string;
  name: string;
  path: string;
  memory_scope: string;
  note: string | null;
}

const ANTIDETECT_PROVIDERS: {
  id: AntidetectProvider;
  label: string;
  defaultUrl: string;
}[] = [
  { id: "mostlogin", label: "MostLogin", defaultUrl: "http://127.0.0.1:30898" },
  { id: "adspower", label: "AdsPower", defaultUrl: "http://127.0.0.1:50325" },
  { id: "dolphin", label: "Dolphin{anty}", defaultUrl: "http://127.0.0.1:3001" },
  { id: "octo", label: "Octo Browser", defaultUrl: "http://127.0.0.1:58888" },
  { id: "gologin", label: "GoLogin", defaultUrl: "http://127.0.0.1:36912" },
  { id: "bitbrowser", label: "BitBrowser", defaultUrl: "http://127.0.0.1:54345" },
  { id: "undetectable", label: "Undetectable", defaultUrl: "http://127.0.0.1:25325" },
  { id: "linkensphere", label: "Linken Sphere", defaultUrl: "http://127.0.0.1:40080" },
  { id: "multilogin", label: "Multilogin", defaultUrl: "http://127.0.0.1:35000" },
];

function providerMeta(id: AntidetectProvider) {
  return (
    ANTIDETECT_PROVIDERS.find((p) => p.id === id) ?? ANTIDETECT_PROVIDERS[0]
  );
}

function engineBadge(engine: EngineKind): string {
  switch (engine) {
    case "opencode":
      return "OC";
    case "claude_code":
      return "CC";
    case "cursor":
      return "CR";
    case "codex":
      return "CX";
    case "custom_cli":
      return "CLI";
    default:
      return "AG";
  }
}

function engineLabel(engine: EngineKind): string {
  switch (engine) {
    case "opencode":
      return "OpenCode";
    case "claude_code":
      return "Claude Code";
    case "cursor":
      return "Cursor";
    case "codex":
      return "Codex";
    case "custom_cli":
      return "Свой CLI";
    default:
      return "Antigravity";
  }
}

interface ProfileStatus {
  name: string;
  engine: EngineKind;
  mode: LaunchMode;
  pid: number | null;
  ram_mb: number | null;
  process_count: number | null;
  titlebar_color: string;
  default_project: string;
  chrome_profile: string | null;
  browser_path: string | null;
  antidetect_provider: AntidetectProvider | null;
  mostlogin_profile_id: string | null;
  proxy: string | null;
  manual_proxy: string | null;
  proxy_id: string | null;
  proxy_display: string | null;
  custom_command: string | null;
  extra_env: string | null;
  ssh_status: string;
  tags: string[];
  conversations_count: number;
  last_active_at: number | null;
  recent_turns_5h: number;
}

interface ProxyStatusBadge {
  ok: boolean;
  text: string;
}

interface UpdateCheckInfo {
  latest: string;
  url: string;
  hasUpdate: boolean;
  portableZipUrl?: string;
}

function formatRelativeTime(ts: number | null): string {
  if (!ts || ts <= 0) return "нет истории";
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - ts);
  if (diff < 60) return "только что";
  if (diff < 3600) return `${Math.floor(diff / 60)}м назад`;
  if (diff < 86400) return `${Math.floor(diff / 3600)}ч назад`;
  return `${Math.floor(diff / 86400)}д назад`;
}

interface SystemImportStats {
  files_copied: number;
  bytes_copied: number;
  copied_user_data: boolean;
  copied_gemini: boolean;
  copied_extensions: boolean;
}

interface IndexStats {
  profiles_scanned: number;
  documents_indexed: number;
}

interface ChatSearchHit {
  profile_name: string;
  conversation_id: string;
  title: string;
  snippet: string;
  file_path: string;
  updated_at: number;
}

interface MemoryCard {
  id: number;
  scope: string;
  title: string;
  content: string;
  tags: string;
  source_profile: string;
  created_at: number;
  updated_at: number;
}

interface ConversationSummary {
  conversation_id: string;
  title: string;
  updated_at: number;
  has_transcript: boolean;
  artifact_count: number;
}

interface HandoffBundle {
  profile_name: string;
  conversation_id: string | null;
  prompt: string;
  source_files: number;
  transcript_messages: number;
  memory_cards_used: number;
}

interface RussianPatchStatus {
  supported: boolean;
  patched: boolean;
  has_backup: boolean;
  target_path: string | null;
}

interface AssistantSettings {
  enable_mcp_memory: boolean;
  enable_ru_patch: boolean;
  gemini_api_key: string | null;
  ru_patch_status: RussianPatchStatus;
}

interface ProxyTestResult {
  ip: string;
  country: string;
  country_code: string;
  city: string;
  latency_ms: number;
}

interface MostLoginSettings {
  provider: AntidetectProvider;
  api_url: string;
  api_token: string | null;
}

interface MostLoginProfileInfo {
  id: string;
  name: string;
}

type StoreKind = "skill" | "mcp";
type StoreFilter = "all" | "skill" | "mcp" | "user" | "installed";

interface StoreCatalogEntry {
  id: string;
  kind: StoreKind;
  name: string;
  summary: string;
  description: string;
  version: string;
  source: string;
  permissions: string[];
  token_estimate: number;
  skill_markdown: string | null;
  mcp_command: string | null;
  mcp_args: string[];
  env_keys: string[];
  installed_in: string[];
  cached: boolean;
}

interface AgentTask {
  id: number;
  scope: string;
  title: string;
  description: string;
  status: string;
  assigned_to: string;
  branch_name: string;
  result_summary: string;
  role_tag: string;
  claimed_files: string;
  pipeline_next: string;
  created_at: number;
  updated_at: number;
}

interface WorktreeEntryInfo {
  path: string;
  branch: string;
  head: string;
  is_main: boolean;
  dirty_files: number;
  ahead_commits: number;
  changed_files: string[];
}

interface FileOverlapInfo {
  file: string;
  branches: string[];
}

interface WorktreeOverlapReport {
  worktrees: WorktreeEntryInfo[];
  overlaps: FileOverlapInfo[];
}

interface ProjectBrief {
  scope: string;
  goal: string;
  rules: string;
  updated_at: number;
}

interface TeamEvent {
  id: number;
  actor: string;
  action: string;
  details: string;
  created_at: number;
}

interface FileLockInfo {
  task_id: number;
  task_title: string;
  assigned_to: string;
  branch_name: string;
  files: string[];
}

interface SnapshotInfo {
  id: string;
  reason: string;
  scope: string;
  created_at: number;
  files_count: number;
}

function formatBrowserLabel(
  p: ProfileStatus,
  mlProfiles: MostLoginProfileInfo[],
  providerLabel: string
): string {
  if (p.mostlogin_profile_id) {
    const matched = mlProfiles.find((m) => m.id === p.mostlogin_profile_id);
    if (matched) {
      return `${providerLabel}: ${matched.name}`;
    }
    const shortId =
      p.mostlogin_profile_id.length > 12
        ? `${p.mostlogin_profile_id.slice(0, 12)}...`
        : p.mostlogin_profile_id;
    return `${providerLabel} (${shortId})`;
  }
  if (p.browser_path) {
    const exeName = p.browser_path.split(/[/\\]/).pop();
    return exeName || p.browser_path;
  }
  if (p.proxy_display) {
    return "Авто (изолированный под прокси)";
  }
  return p.chrome_profile ? `Авто (${p.chrome_profile})` : "Авто (Chrome/Edge)";
}

export default function App() {
  const [profiles, setProfiles] = useState<ProfileStatus[]>([]);
  const [autostart, setAutostart] = useState(false);
  const [interceptOauth, setInterceptOauth] = useState(true);
  const [statusMsg, setStatusMsg] = useState<string>("");
  const [busy, setBusy] = useState(false);
  const [testingKey, setTestingKey] = useState<string | null>(null);
  const [showAbout, setShowAbout] = useState(false);
  const [appVersion, setAppVersion] = useState("3.4.0");
  const [v3Section, setV3Section] = useState<V3Section>(() => {
    const saved = localStorage.getItem("antipod_v3_section");
    if (
      saved === "workspaces" ||
      saved === "engines" ||
      saved === "proxies" ||
      saved === "team" ||
      saved === "memory" ||
      saved === "store" ||
      saved === "activity" ||
      saved === "settings"
    ) {
      return saved;
    }
    return "engines";
  });
  const [enginesView, setEnginesView] = useState<EnginesViewMode>(() => {
    const saved = localStorage.getItem("antipod_engines_view");
    return saved === "table" ? "table" : "grid";
  });
  const [showCmdPalette, setShowCmdPalette] = useState(false);
  const [cmdQuery, setCmdQuery] = useState("");
  const [proxyPool, setProxyPool] = useState<ProxyPoolItem[]>([]);
  const [proxyPoolStatuses, setProxyPoolStatuses] = useState<
    Record<string, ProxyStatusBadge>
  >({});
  const [editingPoolId, setEditingPoolId] = useState<string | null>(null);
  const [poolName, setPoolName] = useState("");
  const [poolUrl, setPoolUrl] = useState("");
  const [poolNote, setPoolNote] = useState("");
  const [workspaces, setWorkspaces] = useState<WorkspaceEntry[]>([]);
  const [editingWsId, setEditingWsId] = useState<string | null>(null);
  const [wsName, setWsName] = useState("");
  const [wsPath, setWsPath] = useState("");
  const [wsScope, setWsScope] = useState("global");
  const [wsNote, setWsNote] = useState("");
  const [profileSort, setProfileSort] = useState<ProfileSort>(() => {
    const saved = localStorage.getItem("antipod_profile_sort");
    return saved === "name" || saved === "order" ? saved : "running";
  });
  const [selectedTag, setSelectedTag] = useState<string>("");
  const [watchMode, setWatchMode] = useState<boolean>(() => {
    return localStorage.getItem("antipod_watch_mode") === "1";
  });
  const prevRunningRef = useRef<Record<string, boolean>>({});
  const manualStopRef = useRef<Set<string>>(new Set());
  const [selfUpdating, setSelfUpdating] = useState(false);
  const [openMenuFor, setOpenMenuFor] = useState<string | null>(null);
  const [showProfileModal, setShowProfileModal] = useState(false);
  const [profileFilter, setProfileFilter] = useState("");
  const [showSystemImport, setShowSystemImport] = useState(false);
  const [sysImportName, setSysImportName] = useState("main");
  const [sysImportMode, setSysImportMode] = useState<LaunchMode>("ide");

  const [memoryTab, setMemoryTab] = useState<"search" | "cards">("search");
  const [chatQuery, setChatQuery] = useState("");
  const [chatHits, setChatHits] = useState<ChatSearchHit[]>([]);
  const [memoryCards, setMemoryCards] = useState<MemoryCard[]>([]);
  const [memTitle, setMemTitle] = useState("");
  const [memScope, setMemScope] = useState("global");
  const [memTags, setMemTags] = useState("");
  const [memContent, setMemContent] = useState("");

  const [storeItems, setStoreItems] = useState<StoreCatalogEntry[]>([]);
  const [storeFilter, setStoreFilter] = useState<StoreFilter>("all");
  const [storeSearch, setStoreSearch] = useState("");
  const [activeStoreItem, setActiveStoreItem] =
    useState<StoreCatalogEntry | null>(null);
  const [storeTarget, setStoreTarget] = useState("global");
  const [storeEnvInputs, setStoreEnvInputs] = useState<Record<string, string>>(
    {}
  );
  const [showNewSkillModal, setShowNewSkillModal] = useState(false);
  const [newSkillName, setNewSkillName] = useState("");
  const [newSkillSummary, setNewSkillSummary] = useState("");
  const [newSkillMarkdown, setNewSkillMarkdown] = useState(
    "---\nname: my-custom-skill\ndescription: Описание нового скилла\n---\n\n# Инструкция\n1. Чётко следуй требованиям задачи.\n"
  );
  const [newSkillPerms, setNewSkillPerms] = useState<string[]>(["Файлы"]);

  const [agentTasks, setAgentTasks] = useState<AgentTask[]>([]);
  const [teamTab, setTeamTab] = useState<"board" | "branches" | "pipeline">("board");
  const [taskTitle, setTaskTitle] = useState("");
  const [taskScope, setTaskScope] = useState("global");
  const [taskBranch, setTaskBranch] = useState("");
  const [taskDesc, setTaskDesc] = useState("");
  const [taskRole, setTaskRole] = useState<"arch" | "code" | "review">("code");
  const [taskFiles, setTaskFiles] = useState("");
  const [taskPipelineNext, setTaskPipelineNext] = useState("");
  const [taskAssignee, setTaskAssignee] = useState("");
  const [taskSummaryDrafts, setTaskSummaryDrafts] = useState<Record<number, string>>({});

  const [wtRepoPath, setWtRepoPath] = useState("");
  const [worktrees, setWorktrees] = useState<WorktreeEntryInfo[]>([]);
  const [wtOverlaps, setWtOverlaps] = useState<FileOverlapInfo[]>([]);
  const [wtLoading, setWtLoading] = useState(false);
  const [wtRemoveAfterMerge, setWtRemoveAfterMerge] = useState(true);

  const [teamEvents, setTeamEvents] = useState<TeamEvent[]>([]);
  const [fileLocks, setFileLocks] = useState<FileLockInfo[]>([]);
  const [briefGoal, setBriefGoal] = useState("");
  const [briefRules, setBriefRules] = useState("");
  const [showBriefEditor, setShowBriefEditor] = useState(false);

  const [snapshots, setSnapshots] = useState<SnapshotInfo[]>([]);
  const [snapReason, setSnapReason] = useState("");

  const [enableMcpMemory, setEnableMcpMemory] = useState(true);
  const [enableRuPatch, setEnableRuPatch] = useState(false);
  const [geminiApiKey, setGeminiApiKey] = useState("");
  const [ruPatchStatus, setRuPatchStatus] = useState<RussianPatchStatus | null>(null);

  const [handoffData, setHandoffData] = useState<HandoffBundle | null>(null);
  const [handoffConversations, setHandoffConversations] = useState<
    ConversationSummary[]
  >([]);
  const [handoffTargetProfile, setHandoffTargetProfile] = useState("");
  const [handoffFormat, setHandoffFormat] = useState<"native" | "neutral">(
    "native"
  );
  const [handoffCopyBranch, setHandoffCopyBranch] = useState(true);
  const [handoffCloseSource, setHandoffCloseSource] = useState(false);
  const [handoffLinkSsh, setHandoffLinkSsh] = useState(false);
  const [handoffCompressing, setHandoffCompressing] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateCheckInfo | null>(null);
  const [checkingUpdate, setCheckingUpdate] = useState(false);

  const [provider, setProvider] = useState<AntidetectProvider>("mostlogin");
  const [mlApiUrl, setMlApiUrl] = useState("http://127.0.0.1:30898");
  const [mlApiToken, setMlApiToken] = useState("");
  const [mlProfiles, setMlProfiles] = useState<MostLoginProfileInfo[]>([]);
  const [mlLoading, setMlLoading] = useState(false);

  const [proxyStatuses, setProxyStatuses] = useState<
    Record<string, ProxyStatusBadge>
  >({});
  const [logs, setLogs] = useState<string[]>([]);

  const [newName, setNewName] = useState("");
  const [newEngine, setNewEngine] = useState<EngineKind>("antigravity");
  const [newMode, setNewMode] = useState<LaunchMode>("ide");
  const [newCustomCommand, setNewCustomCommand] = useState("");
  const [newExtraEnv, setNewExtraEnv] = useState("");
  const [newColor, setNewColor] = useState("#2b3a55");
  const [newProject, setNewProject] = useState("C:\\Projects");
  const [newChromeProfile, setNewChromeProfile] = useState("Profile 1");
  const [newBrowserPath, setNewBrowserPath] = useState("");
  const [newProfileProvider, setNewProfileProvider] = useState<
    "" | AntidetectProvider
  >("");
  const [newMostLoginId, setNewMostLoginId] = useState("");
  const [newProxyMode, setNewProxyMode] = useState<"pool" | "manual">("manual");
  const [newProxyId, setNewProxyId] = useState("");
  const [newProxy, setNewProxy] = useState("");
  const [newTags, setNewTags] = useState("");
  const [editingOriginalName, setEditingOriginalName] = useState<string | null>(
    null
  );

  function notifyUser(title: string, body: string) {
    setStatusMsg(`${title}: ${body}`);
    void invoke("add_log", { message: `${title}: ${body}` });
    if (typeof Notification !== "undefined") {
      if (Notification.permission === "granted") {
        new Notification(title, { body });
      } else if (Notification.permission === "default") {
        void Notification.requestPermission().then((perm) => {
          if (perm === "granted") {
            new Notification(title, { body });
          }
        });
      }
    }
  }

  async function refresh() {
    try {
      const [
        list,
        auto,
        intercept,
        notice,
        logList,
        poolList,
        wsList,
        storeList,
        taskList,
        snapList,
        eventList,
        lockList,
      ] = await Promise.all([
        invoke<ProfileStatus[]>("list_profiles"),
        invoke<boolean>("get_autostart"),
        invoke<boolean>("get_intercept_oauth"),
        invoke<string | null>("poll_oauth_notice"),
        invoke<string[]>("get_logs"),
        invoke<ProxyPoolItem[]>("list_proxy_pool"),
        invoke<WorkspaceEntry[]>("list_workspaces"),
        invoke<StoreCatalogEntry[]>("list_store_items"),
        invoke<AgentTask[]>("list_agent_tasks", { scope: null, status: null }),
        invoke<SnapshotInfo[]>("list_config_snapshots"),
        invoke<TeamEvent[]>("list_team_events", { limit: 30 }),
        invoke<FileLockInfo[]>("list_file_locks", { scope: null }),
      ]);
      setProxyPool(poolList);
      setWorkspaces(wsList);
      setStoreItems(storeList);
      setAgentTasks(taskList);
      setSnapshots(snapList);
      setTeamEvents(eventList);
      setFileLocks(lockList);
      if (!wtRepoPath && list.length > 0) {
        setWtRepoPath(list[0].default_project);
      }
      if (!taskAssignee && list.length > 0) {
        setTaskAssignee(list[0].name);
      }
      setActiveStoreItem((prev) =>
        prev ? storeList.find((x) => x.id === prev.id) ?? null : null
      );
      for (const p of list) {
        const wasRunning = prevRunningRef.current[p.name];
        const isRunning = p.pid !== null;
        if (wasRunning && !isRunning) {
          if (manualStopRef.current.has(p.name)) {
            manualStopRef.current.delete(p.name);
          } else if (watchMode) {
            notifyUser(
              `Профиль "${p.name}" остановился`,
              "Процесс Antigravity неожиданно завершился."
            );
          }
        }
        prevRunningRef.current[p.name] = isRunning;
      }
      setProfiles(list);
      setAutostart(auto);
      setInterceptOauth(intercept);
      setLogs(logList);
      if (notice) {
        setStatusMsg(notice);
      }
    } catch (err) {
      setStatusMsg(`Ошибка загрузки: ${String(err)}`);
    }
  }

  useEffect(() => {
    void refresh();
    const timer = setInterval(() => void refresh(), 3000);
    return () => clearInterval(timer);
  }, []);

  useEffect(() => {
    void getVersion()
      .then((v) => {
        setAppVersion(v);
        void fetch(
          "https://api.github.com/repos/pirotehnikng-cloud/antipod/releases/latest",
          { headers: { Accept: "application/vnd.github+json" } }
        )
          .then((r) => (r.ok ? r.json() : null))
          .then(
            (
              data: {
                tag_name?: string;
                html_url?: string;
                assets?: { name?: string; browser_download_url?: string }[];
              } | null
            ) => {
              if (!data) return;
              const latest = (data.tag_name ?? "").replace(/^v/i, "").trim();
              const current = v.replace(/^v/i, "").trim();
              if (latest && latest !== current) {
                const portable = (data.assets ?? []).find((a) =>
                  (a.name ?? "").toLowerCase().includes("portable.zip")
                );
                setUpdateInfo({
                  latest,
                  url:
                    data.html_url ||
                    "https://github.com/pirotehnikng-cloud/antipod/releases/latest",
                  hasUpdate: true,
                  portableZipUrl: portable?.browser_download_url,
                });
              }
            }
          )
          .catch(() => {});
      })
      .catch(() => {});
    void (async () => {
      try {
        const aSettings = await invoke<AssistantSettings>(
          "get_assistant_settings"
        );
        setEnableMcpMemory(aSettings.enable_mcp_memory);
        setEnableRuPatch(aSettings.enable_ru_patch);
        setGeminiApiKey(aSettings.gemini_api_key ?? "");
        setRuPatchStatus(aSettings.ru_patch_status);
      } catch {
        // ignore
      }
      try {
        const settings = await invoke<MostLoginSettings>(
          "get_mostlogin_settings"
        );
        const activeProvider = settings.provider || "mostlogin";
        setProvider(activeProvider);
        setMlApiUrl(settings.api_url || providerMeta(activeProvider).defaultUrl);
        setMlApiToken(settings.api_token ?? "");
        if (settings.api_token || activeProvider !== "mostlogin") {
          const loaded = await invoke<MostLoginProfileInfo[]>(
            "fetch_antidetect_profiles",
            {
              provider: activeProvider,
              apiUrl: settings.api_url,
              apiToken: settings.api_token,
            }
          );
          setMlProfiles(loaded);
        }
      } catch {
        // Клиент антидетект-браузера может быть не запущен при старте AntiPod
      }
    })();
  }, []);

  const totalRamMb = profiles.reduce((acc, p) => acc + (p.ram_mb ?? 0), 0);

  async function handleLaunch(name: string) {
    setBusy(true);
    setStatusMsg("");
    try {
      const pid = await invoke<number>("launch_profile", { name });
      setStatusMsg(`Профиль "${name}" запущен (PID ${pid})`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Не удалось запустить "${name}": ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleStop(name: string) {
    manualStopRef.current.add(name);
    setBusy(true);
    try {
      await invoke("stop_profile", { name });
      setStatusMsg(`Профиль "${name}" остановлен`);
      await refresh();
    } catch (err) {
      manualStopRef.current.delete(name);
      setStatusMsg(`Ошибка остановки: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleFocus(name: string) {
    try {
      await invoke("focus_profile", { name });
      setStatusMsg(`Переключено на окно профиля "${name}"`);
    } catch (err) {
      setStatusMsg(`Не удалось сфокусировать "${name}": ${String(err)}`);
    }
  }

  async function handleOpenBrowser(p: ProfileStatus) {
    setBusy(true);
    const label = providerMeta(provider).label;
    try {
      const pid = await invoke<number>("open_chrome_oauth", { name: p.name });
      if (p.mostlogin_profile_id) {
        const pidPart = pid > 0 ? ` (PID ${pid})` : "";
        setStatusMsg(`Открыт профиль ${label} для "${p.name}"${pidPart}`);
      } else {
        setStatusMsg(`Открыт браузер для профиля "${p.name}"`);
      }
    } catch (err) {
      setStatusMsg(`Ошибка запуска браузера: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleCloseMostLogin(name: string) {
    setBusy(true);
    const label = providerMeta(provider).label;
    try {
      await invoke("close_mostlogin_window", { name });
      setStatusMsg(`Окно ${label} для "${name}" закрыто`);
    } catch (err) {
      setStatusMsg(`Не удалось закрыть окно ${label}: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  function handleProviderChange(next: AntidetectProvider) {
    const prevDefault = providerMeta(provider).defaultUrl;
    const nextDefault = providerMeta(next).defaultUrl;
    setProvider(next);
    if (!mlApiUrl.trim() || mlApiUrl.trim() === prevDefault) {
      setMlApiUrl(nextDefault);
    }
    setMlProfiles([]);
  }

  async function handleSaveMostLogin() {
    setMlLoading(true);
    const label = providerMeta(provider).label;
    try {
      await invoke("save_antidetect_config", {
        provider,
        apiUrl: mlApiUrl.trim(),
        apiToken: mlApiToken.trim() || null,
      });
      setStatusMsg(`Настройки ${label} Local API сохранены`);
    } catch (err) {
      setStatusMsg(`Ошибка сохранения ${label} API: ${String(err)}`);
    } finally {
      setMlLoading(false);
    }
  }

  async function handleLoadMostLoginProfiles() {
    setMlLoading(true);
    const meta = providerMeta(provider);
    setStatusMsg(`Загружаем список профилей из ${meta.label}...`);
    try {
      const cleanUrl = mlApiUrl.trim() || meta.defaultUrl;
      const cleanToken = mlApiToken.trim() || null;
      await invoke("save_antidetect_config", {
        provider,
        apiUrl: cleanUrl,
        apiToken: cleanToken,
      });
      const list = await invoke<MostLoginProfileInfo[]>(
        "fetch_antidetect_profiles",
        {
          provider,
          apiUrl: cleanUrl,
          apiToken: cleanToken,
        }
      );
      setMlProfiles(list);
      setStatusMsg(
        list.length > 0
          ? `Загружено профилей ${meta.label}: ${list.length}. Выбери нужный в списке ниже.`
          : `${meta.label} ответил успешно, но список профилей пуст.`
      );
    } catch (err) {
      setStatusMsg(`Ошибка ${meta.label} API: ${String(err)}`);
    } finally {
      setMlLoading(false);
    }
  }

  async function handleTestProxy(
    rawProxy: string,
    key: string,
    label: string,
    profileName?: string
  ) {
    const trimmed = rawProxy.trim();
    if (!trimmed) {
      setStatusMsg("Сначала укажи адрес прокси для проверки");
      return;
    }
    setTestingKey(key);
    setStatusMsg(`Проверяем прокси (${label})...`);
    try {
      const res = await invoke<ProxyTestResult>("test_proxy_connection", {
        proxy: trimmed,
      });
      const cityPart = res.city ? `, ${res.city}` : "";
      const summary = `${res.ip} · ${res.country_code}${cityPart} · ${res.latency_ms} мс`;
      if (profileName) {
        setProxyStatuses((prev) => ({
          ...prev,
          [profileName]: { ok: true, text: summary },
        }));
      }
      const msg = `Прокси (${label}) работает: ${res.ip} · ${res.country} (${res.country_code})${cityPart} · ${res.latency_ms} мс`;
      setStatusMsg(msg);
      void invoke("add_log", { message: msg });
    } catch (err) {
      if (profileName) {
        setProxyStatuses((prev) => ({
          ...prev,
          [profileName]: { ok: false, text: String(err) },
        }));
      }
      const msg = `Прокси (${label}) не прошёл проверку: ${String(err)}`;
      setStatusMsg(msg);
      void invoke("add_log", { message: msg });
    } finally {
      setTestingKey(null);
    }
  }

  async function handleTestAllProxies() {
    const withProxy = profiles.filter((p) => p.proxy && p.proxy.trim());
    if (withProxy.length === 0) {
      setStatusMsg("Нет профилей с настроенным прокси");
      return;
    }
    for (const p of withProxy) {
      await handleTestProxy(p.proxy!, `card:${p.name}`, p.name, p.name);
    }
    await refresh();
  }

  async function handleLaunchAll() {
    const stopped = profiles.filter((p) => p.pid === null);
    if (stopped.length === 0) {
      setStatusMsg("Все профили уже запущены");
      return;
    }
    setBusy(true);
    let launched = 0;
    try {
      for (const p of stopped) {
        try {
          await invoke<number>("launch_profile", { name: p.name });
          launched += 1;
          await new Promise((r) => setTimeout(r, 600));
        } catch (err) {
          void invoke("add_log", {
            message: `Ошибка пакетного запуска "${p.name}": ${String(err)}`,
          });
        }
      }
      setStatusMsg(`Пакетный запуск: стартовало профилей ${launched} из ${stopped.length}`);
      await refresh();
    } finally {
      setBusy(false);
    }
  }

  async function handleStopAll() {
    const running = profiles.filter((p) => p.pid !== null);
    if (running.length === 0) {
      setStatusMsg("Нет активных профилей");
      return;
    }
    setBusy(true);
    try {
      for (const p of running) {
        manualStopRef.current.add(p.name);
        await invoke("stop_profile", { name: p.name });
      }
      setStatusMsg(`Остановлено профилей: ${running.length}`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка остановки: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleClearCache(name: string) {
    setBusy(true);
    try {
      const freed = await invoke<number>("clear_profile_cache", { name });
      const mb = (freed / (1024 * 1024)).toFixed(1);
      setStatusMsg(`Кэш профиля "${name}" очищен (освобождено ${mb} MB)`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка очистки кэша: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  function handleDuplicateProfile(p: ProfileStatus) {
    setEditingOriginalName(null);
    setNewName(`${p.name}-copy`);
    setNewEngine(p.engine ?? "antigravity");
    setNewMode(p.mode);
    setNewCustomCommand(p.custom_command ?? "");
    setNewExtraEnv(p.extra_env ?? "");
    setNewColor(p.titlebar_color);
    setNewProject(p.default_project);
    setNewChromeProfile(p.chrome_profile ?? "");
    setNewBrowserPath(p.browser_path ?? "");
    setNewProfileProvider(p.antidetect_provider ?? "");
    setNewMostLoginId(p.mostlogin_profile_id ?? "");
    setNewProxyMode(p.proxy_id ? "pool" : "manual");
    setNewProxyId(p.proxy_id ?? "");
    setNewProxy(p.manual_proxy ?? p.proxy ?? "");
    setNewTags((p.tags ?? []).join(", "));
    setShowProfileModal(true);
    setStatusMsg(
      `Копирование "${p.name}" — проверьте имя и нажмите «Сохранить»`
    );
  }

  function handleEditProfile(p: ProfileStatus) {
    setEditingOriginalName(p.name);
    setNewName(p.name);
    setNewEngine(p.engine ?? "antigravity");
    setNewMode(p.mode);
    setNewCustomCommand(p.custom_command ?? "");
    setNewExtraEnv(p.extra_env ?? "");
    setNewColor(p.titlebar_color);
    setNewProject(p.default_project);
    setNewChromeProfile(p.chrome_profile ?? "");
    setNewBrowserPath(p.browser_path ?? "");
    setNewProfileProvider(p.antidetect_provider ?? "");
    setNewMostLoginId(p.mostlogin_profile_id ?? "");
    setNewProxyMode(p.proxy_id ? "pool" : "manual");
    setNewProxyId(p.proxy_id ?? "");
    setNewProxy(p.manual_proxy ?? (!p.proxy_id ? p.proxy ?? "" : ""));
    setNewTags((p.tags ?? []).join(", "));
    setShowProfileModal(true);
    setStatusMsg(`Редактирование профиля "${p.name}"`);
  }

  function handleOpenNewProfileModal() {
    setEditingOriginalName(null);
    setNewName("");
    setNewEngine("antigravity");
    setNewCustomCommand("");
    setNewExtraEnv("");
    setNewBrowserPath("");
    setNewProfileProvider("");
    setNewMostLoginId("");
    setNewProxyMode(proxyPool.length > 0 ? "pool" : "manual");
    setNewProxyId("");
    setNewProxy("");
    setNewTags("");
    setShowProfileModal(true);
  }

  async function handleConnectSsh(name: string) {
    setBusy(true);
    try {
      const msg = await invoke<string>("connect_profile_ssh", {
        name,
        mode: "junction",
      });
      setStatusMsg(msg);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка подключения SSH: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleDisconnectSsh(name: string) {
    setBusy(true);
    try {
      const msg = await invoke<string>("disconnect_profile_ssh", { name });
      setStatusMsg(msg);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка отключения SSH: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  function handleSelectSection(next: V3Section) {
    setV3Section(next);
    localStorage.setItem("antipod_v3_section", next);
    if (next === "memory") {
      void (async () => {
        try {
          const [cards, hits] = await Promise.all([
            invoke<MemoryCard[]>("list_memory_cards", { limit: 50 }),
            invoke<ChatSearchHit[]>("search_memory_chats", {
              query: chatQuery,
              limit: 25,
            }),
          ]);
          setMemoryCards(cards);
          setChatHits(hits);
        } catch {
          // ignore
        }
      })();
    }
  }

  function handleEnginesViewChange(next: EnginesViewMode) {
    setEnginesView(next);
    localStorage.setItem("antipod_engines_view", next);
  }

  async function handleSaveProxyPool(e: FormEvent) {
    e.preventDefault();
    if (!poolName.trim() || !poolUrl.trim()) return;
    setBusy(true);
    try {
      const updated = await invoke<ProxyPoolItem[]>("save_proxy_pool_entry", {
        input: {
          id: editingPoolId,
          name: poolName.trim(),
          url: poolUrl.trim(),
          note: poolNote.trim() || null,
        },
      });
      setProxyPool(updated);
      setEditingPoolId(null);
      setPoolName("");
      setPoolUrl("");
      setPoolNote("");
      setStatusMsg("Прокси сохранён в пул");
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка сохранения прокси: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleDeleteProxyPool(id: string) {
    setBusy(true);
    try {
      const updated = await invoke<ProxyPoolItem[]>("delete_proxy_pool_entry", {
        id,
      });
      setProxyPool(updated);
      setStatusMsg("Прокси удалён из пула");
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка удаления прокси: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleTestPoolEntry(item: ProxyPoolItem) {
    setTestingKey(`pool:${item.id}`);
    try {
      const res = await invoke<ProxyTestResult>("test_proxy_connection", {
        proxy: item.url,
      });
      const cityPart = res.city ? `, ${res.city}` : "";
      setProxyPoolStatuses((prev) => ({
        ...prev,
        [item.id]: {
          ok: true,
          text: `${res.ip} · ${res.country_code}${cityPart} · ${res.latency_ms} мс`,
        },
      }));
    } catch (err) {
      setProxyPoolStatuses((prev) => ({
        ...prev,
        [item.id]: { ok: false, text: String(err) },
      }));
    } finally {
      setTestingKey(null);
    }
  }

  async function handleTestAllPoolEntries() {
    for (const item of proxyPool) {
      await handleTestPoolEntry(item);
    }
  }

  async function handleSaveWorkspace(e: FormEvent) {
    e.preventDefault();
    if (!wsName.trim() || !wsPath.trim()) return;
    setBusy(true);
    try {
      const updated = await invoke<WorkspaceEntry[]>("save_workspace", {
        input: {
          id: editingWsId,
          name: wsName.trim(),
          path: wsPath.trim(),
          memory_scope: wsScope.trim() || "global",
          note: wsNote.trim() || null,
        },
      });
      setWorkspaces(updated);
      setEditingWsId(null);
      setWsName("");
      setWsPath("");
      setWsScope("global");
      setWsNote("");
      setStatusMsg("Проект сохранён");
    } catch (err) {
      setStatusMsg(`Ошибка сохранения проекта: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleDeleteWorkspace(id: string) {
    setBusy(true);
    try {
      const updated = await invoke<WorkspaceEntry[]>("delete_workspace", {
        id,
      });
      setWorkspaces(updated);
      setStatusMsg("Проект удалён из списка (файлы на диске не затронуты)");
    } catch (err) {
      setStatusMsg(`Ошибка удаления проекта: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handlePickWorkspaceFolder() {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      setWsPath(selected);
      if (!wsName.trim()) {
        const base = selected.split(/[/\\]/).filter(Boolean).pop() || "Project";
        setWsName(base);
        setWsScope(base.toLowerCase());
      }
    }
  }

  async function handleHideToTray() {
    try {
      await invoke("hide_to_tray");
    } catch (err) {
      setStatusMsg(`Не удалось свернуть в трей: ${String(err)}`);
    }
  }

  function handleToggleWatchMode() {
    const next = !watchMode;
    setWatchMode(next);
    localStorage.setItem("antipod_watch_mode", next ? "1" : "0");
    if (next && typeof Notification !== "undefined" && Notification.permission === "default") {
      void Notification.requestPermission();
    }
    setStatusMsg(
      next
        ? "Умный мониторинг включён: уведомим при сбое профиля или падении прокси"
        : "Умный мониторинг выключен"
    );
  }

  async function handleExportBackup() {
    const dir = await open({ directory: true, multiple: false });
    if (typeof dir !== "string") return;
    setBusy(true);
    try {
      const msg = await invoke<string>("export_backup", { dirPath: dir });
      setStatusMsg(msg);
    } catch (err) {
      setStatusMsg(`Ошибка бэкапа: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handlePrepareAntigravityUpdate() {
    setBusy(true);
    try {
      const msg = await invoke<string>("prepare_antigravity_update");
      setStatusMsg(msg);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка подготовки обновления: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleExportConfig() {
    const dest = await save({
      defaultPath: "profiles.toml",
      filters: [{ name: "TOML конфигурация", extensions: ["toml"] }],
    });
    if (!dest) return;
    try {
      await invoke("export_config", { path: dest });
      setStatusMsg(`Конфигурация сохранена в ${dest}`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка экспорта: ${String(err)}`);
    }
  }

  async function handleImportConfig() {
    const src = await open({
      directory: false,
      multiple: false,
      filters: [{ name: "TOML конфигурация", extensions: ["toml"] }],
    });
    if (typeof src !== "string") return;
    try {
      await invoke("import_config", { path: src });
      setStatusMsg(`Конфигурация импортирована из ${src}`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка импорта: ${String(err)}`);
    }
  }

  async function handleCheckUpdates() {
    setCheckingUpdate(true);
    try {
      const resp = await fetch(
        "https://api.github.com/repos/pirotehnikng-cloud/antipod/releases/latest",
        { headers: { Accept: "application/vnd.github+json" } }
      );
      if (!resp.ok) {
        throw new Error(`HTTP ${resp.status}`);
      }
      const data = (await resp.json()) as {
        tag_name?: string;
        html_url?: string;
        assets?: { name?: string; browser_download_url?: string }[];
      };
      const latest = (data.tag_name ?? "").replace(/^v/i, "").trim();
      const current = appVersion.replace(/^v/i, "").trim();
      const hasUpdate = Boolean(latest && latest !== current);
      const url =
        data.html_url ||
        "https://github.com/pirotehnikng-cloud/antipod/releases/latest";
      const portableAsset = (data.assets ?? []).find((a) =>
        (a.name ?? "").toLowerCase().includes("portable.zip")
      );
      setUpdateInfo({
        latest: latest || current,
        url,
        hasUpdate,
        portableZipUrl: portableAsset?.browser_download_url,
      });
      const msg = hasUpdate
        ? `Доступно обновление AntiPod v${latest} (текущая v${current})`
        : `Установлена актуальная версия AntiPod v${current}`;
      setStatusMsg(msg);
      if (hasUpdate) setShowAbout(true);
      void invoke("add_log", { message: msg });
    } catch (err) {
      setStatusMsg(`Не удалось проверить обновления: ${String(err)}`);
    } finally {
      setCheckingUpdate(false);
    }
  }

  async function handleSelfUpdateAntipod() {
    if (!updateInfo?.portableZipUrl) return;
    setSelfUpdating(true);
    setStatusMsg("Скачиваем обновление и перезапускаем AntiPod...");
    try {
      await invoke("self_update_antipod", {
        downloadUrl: updateInfo.portableZipUrl,
      });
    } catch (err) {
      setStatusMsg(`Ошибка автообновления: ${String(err)}`);
      setSelfUpdating(false);
    }
  }

  async function handleClearLogs() {
    await invoke("clear_logs");
    setLogs([]);
  }

  async function handleSystemImport(e: FormEvent) {
    e.preventDefault();
    const targetName = sysImportName.trim();
    if (!targetName) return;
    setBusy(true);
    setStatusMsg(`Импортируем системный аккаунт в "${targetName}"...`);
    try {
      const stats = await invoke<SystemImportStats>("import_system_profile", {
        name: targetName,
        mode: sysImportMode,
      });
      const mb = (stats.bytes_copied / (1024 * 1024)).toFixed(1);
      setStatusMsg(
        `Системный аккаунт перенесён в "${targetName}" (${stats.files_copied} файлов, ${mb} MB)`
      );
      setShowSystemImport(false);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка импорта из системы: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  function handleSortChange(next: ProfileSort) {
    setProfileSort(next);
    localStorage.setItem("antipod_profile_sort", next);
  }

  async function handleReindexChats() {
    setBusy(true);
    setStatusMsg("Индексируем диалоги и артефакты всех профилей...");
    try {
      const stats = await invoke<IndexStats>("reindex_memory_chats");
      const hits = await invoke<ChatSearchHit[]>("search_memory_chats", {
        query: chatQuery,
        limit: 25,
      });
      setChatHits(hits);
      setStatusMsg(
        `Проиндексировано профилей: ${stats.profiles_scanned}, документов: ${stats.documents_indexed}`
      );
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка индексации: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleSearchChats(e?: FormEvent) {
    if (e) e.preventDefault();
    try {
      const hits = await invoke<ChatSearchHit[]>("search_memory_chats", {
        query: chatQuery,
        limit: 25,
      });
      setChatHits(hits);
    } catch (err) {
      setStatusMsg(`Ошибка поиска: ${String(err)}`);
    }
  }

  async function handleSaveMemoryCard(e: FormEvent) {
    e.preventDefault();
    if (!memTitle.trim() || !memContent.trim()) return;
    try {
      await invoke<number>("save_memory_card", {
        scope: memScope.trim() || "global",
        title: memTitle.trim(),
        content: memContent.trim(),
        tags: memTags.trim(),
        sourceProfile: "gui",
      });
      setMemTitle("");
      setMemTags("");
      setMemContent("");
      const cards = await invoke<MemoryCard[]>("list_memory_cards", {
        limit: 50,
      });
      setMemoryCards(cards);
      setStatusMsg("Карточка памяти сохранена");
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка сохранения памяти: ${String(err)}`);
    }
  }

  async function handleDeleteMemoryCard(id: number) {
    try {
      await invoke("delete_memory_card", { id });
      setMemoryCards((prev) => prev.filter((c) => c.id !== id));
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка удаления карточки: ${String(err)}`);
    }
  }

  function handleOpenStoreItem(item: StoreCatalogEntry) {
    setActiveStoreItem(item);
    const envs: Record<string, string> = {};
    for (const k of item.env_keys) {
      envs[k] = "";
    }
    setStoreEnvInputs(envs);
    if (profiles.length === 1) {
      setStoreTarget(`profile:${profiles[0].name}`);
    } else {
      setStoreTarget("global");
    }
  }

  async function handleInstallStoreItem() {
    if (!activeStoreItem) return;
    setBusy(true);
    try {
      const envPayload: Record<string, string> = {};
      for (const k of activeStoreItem.env_keys) {
        const v = (storeEnvInputs[k] ?? "").trim();
        if (v) envPayload[k] = v;
      }
      const affected = await invoke<number>("install_store_item", {
        itemId: activeStoreItem.id,
        target: storeTarget,
        envValues: Object.keys(envPayload).length > 0 ? envPayload : null,
      });
      setStatusMsg(
        `"${activeStoreItem.name}" установлено (затронуто профилей: ${affected})`
      );
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка установки из Store: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleUninstallStoreItem() {
    if (!activeStoreItem) return;
    setBusy(true);
    try {
      const affected = await invoke<number>("uninstall_store_item", {
        itemId: activeStoreItem.id,
        target: storeTarget,
      });
      setStatusMsg(
        `"${activeStoreItem.name}" удалено (затронуто профилей: ${affected})`
      );
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка удаления из Store: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleCreateCustomSkill(e: FormEvent) {
    e.preventDefault();
    if (!newSkillName.trim() || !newSkillMarkdown.trim()) return;
    setBusy(true);
    try {
      const created = await invoke<StoreCatalogEntry>("save_custom_skill", {
        name: newSkillName.trim(),
        summary: newSkillSummary.trim(),
        markdown: newSkillMarkdown,
        permissions: newSkillPerms.length > 0 ? newSkillPerms : ["Файлы"],
      });
      setShowNewSkillModal(false);
      setNewSkillName("");
      setNewSkillSummary("");
      setStatusMsg(`Скилл "${created.name}" добавлен в AntiPod Store`);
      await refresh();
      setActiveStoreItem({
        ...created,
        installed_in: [],
        cached: true,
      });
    } catch (err) {
      setStatusMsg(`Ошибка создания скилла: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  function quotaPercent5h(p: ProfileStatus): number {
    return Math.min(100, Math.round(((p.recent_turns_5h ?? 0) / 45) * 100));
  }

  function suggestedRoleLabel(p: ProfileStatus): string {
    switch (p.engine) {
      case "opencode":
      case "codex":
        return "Кодер (рутина)";
      case "claude_code":
        return "Ревью и QA";
      case "cursor":
        return "Рефакторинг";
      case "custom_cli":
        return "CLI-воркер";
      default:
        return "Архитектор";
    }
  }

  function pickBestProfileForRole(roleTag: string): ProfileStatus | null {
    if (profiles.length === 0) return null;
    const byQuota = [...profiles].sort(
      (a, b) => (a.recent_turns_5h ?? 0) - (b.recent_turns_5h ?? 0)
    );
    if (roleTag === "code") {
      return (
        byQuota.find(
          (p) => p.engine === "opencode" || p.engine === "codex"
        ) ?? byQuota[0]
      );
    }
    if (roleTag === "review") {
      return (
        byQuota.find((p) => p.engine === "claude_code") ??
        byQuota.find((p) => p.name !== taskAssignee) ??
        byQuota[0]
      );
    }
    return (
      byQuota.find((p) => (p.engine ?? "antigravity") === "antigravity") ??
      byQuota[0]
    );
  }

  async function handleLoadBrief(scopeOverride?: string) {
    const sc = (scopeOverride ?? taskScope).trim() || "global";
    try {
      const b = await invoke<ProjectBrief | null>("get_project_brief", {
        scope: sc,
      });
      setBriefGoal(b?.goal ?? "");
      setBriefRules(b?.rules ?? "");
    } catch {
      // ignore
    }
  }

  async function handleSaveProjectBrief(e: FormEvent) {
    e.preventDefault();
    const sc = taskScope.trim() || "global";
    try {
      await invoke("save_project_brief", {
        scope: sc,
        goal: briefGoal,
        rules: briefRules,
      });
      setStatusMsg(`Брифинг проекта [${sc}] сохранён для всех агентов`);
      setShowBriefEditor(false);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка сохранения брифинга: ${String(err)}`);
    }
  }

  async function handleCreateAgentTask(e: FormEvent) {
    e.preventDefault();
    if (!taskTitle.trim()) return;
    try {
      await invoke("create_agent_task", {
        scope: taskScope.trim() || "global",
        title: taskTitle.trim(),
        description: taskDesc.trim(),
        branchName: taskBranch.trim(),
        roleTag: taskRole,
        claimedFiles: taskFiles.trim() || null,
        pipelineNext: taskPipelineNext.trim() || null,
      });
      setTaskTitle("");
      setTaskDesc("");
      setTaskBranch("");
      setTaskFiles("");
      setTaskPipelineNext("");
      setStatusMsg("Задача добавлена в командную доску");
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка создания задачи: ${String(err)}`);
    }
  }

  async function handleClaimAgentTask(
    id: number,
    assigneeOverride?: string
  ) {
    const who =
      assigneeOverride || taskAssignee.trim() || profiles[0]?.name || "agent";
    try {
      await invoke("claim_agent_task", {
        id,
        assignee: who,
        branchName: `antipod/${who}`,
        claimedFiles: null,
      });
      setStatusMsg(`Задача #${id} закреплена за "${who}"`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Не удалось взять задачу #${id}: ${String(err)}`);
    }
  }

  async function handleAutoDistributeTasks() {
    const open = agentTasks.filter((t) => t.status === "open");
    if (open.length === 0) {
      setStatusMsg("В очереди нет открытых задач для распределения");
      return;
    }
    let assigned = 0;
    for (const t of open) {
      const best = pickBestProfileForRole(t.role_tag || "code");
      if (!best) break;
      try {
        await invoke("claim_agent_task", {
          id: t.id,
          assignee: best.name,
          branchName: t.branch_name || `antipod/${best.name}`,
          claimedFiles: null,
        });
        assigned += 1;
      } catch {
        // skip conflicting
      }
    }
    setStatusMsg(
      `Авто-роутер распределил задач: ${assigned} с учётом ролей и нагрузки 5ч`
    );
    await refresh();
  }

  async function handleMoveTaskStage(id: number, status: string, note?: string) {
    try {
      await invoke("move_agent_task_stage", {
        id,
        status,
        note: note ?? null,
      });
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка смены этапа задачи #${id}: ${String(err)}`);
    }
  }

  async function handleCompleteAgentTask(id: number) {
    const who = taskAssignee.trim() || profiles[0]?.name || "agent";
    const summary = (taskSummaryDrafts[id] ?? "").trim() || "Выполнено через AntiPod";
    try {
      await invoke("complete_agent_task", {
        id,
        assignee: who,
        resultSummary: summary,
      });
      setStatusMsg(`Задача #${id} отмечена завершённой`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка завершения задачи #${id}: ${String(err)}`);
    }
  }

  async function handleDeleteAgentTask(id: number) {
    try {
      await invoke("delete_agent_task", { id });
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка удаления задачи: ${String(err)}`);
    }
  }

  async function handleLoadWorktrees(pathOverride?: string) {
    const targetPath = (pathOverride ?? wtRepoPath).trim();
    if (!targetPath) return;
    setWtLoading(true);
    try {
      const report = await invoke<WorktreeOverlapReport>(
        "inspect_project_worktrees",
        {
          repoPath: targetPath,
        }
      );
      setWorktrees(report.worktrees);
      setWtOverlaps(report.overlaps);
      if (report.worktrees.length === 0) {
        setStatusMsg("В выбранной папке не найден Git-репозиторий");
      }
    } catch (err) {
      setStatusMsg(`Ошибка чтения worktree: ${String(err)}`);
    } finally {
      setWtLoading(false);
    }
  }

  async function handleMergeWorktree(wt: WorktreeEntryInfo) {
    setBusy(true);
    try {
      const msg = await invoke<string>("merge_project_worktree", {
        repoPath: wtRepoPath.trim(),
        branch: wt.branch,
        worktreePath: wt.path,
        removeWorktree: wtRemoveAfterMerge,
      });
      setStatusMsg(msg);
      await handleLoadWorktrees();
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка Merge: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleCreateSnapshot() {
    setBusy(true);
    try {
      const info = await invoke<SnapshotInfo>("create_config_snapshot", {
        reason: snapReason.trim() || "Ручной снимок конфигов",
        scope: "global",
      });
      setSnapReason("");
      setStatusMsg(`Снимок ${info.id} создан (${info.files_count} файлов)`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка создания снимка: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleRestoreSnapshot(id: string) {
    setBusy(true);
    try {
      const count = await invoke<number>("restore_config_snapshot", { id });
      setStatusMsg(`Выполнен откат ${id} (восстановлено файлов: ${count})`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка отката снимка: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleDeleteSnapshot(id: string) {
    try {
      await invoke("delete_config_snapshot", { id });
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка удаления снимка: ${String(err)}`);
    }
  }

  async function handleSaveAssistantSettings(
    applyPatchNow: boolean,
    overrideRu?: boolean
  ) {
    const nextRu = overrideRu !== undefined ? overrideRu : enableRuPatch;
    setBusy(true);
    try {
      const res = await invoke<AssistantSettings>("save_assistant_config", {
        enableMcpMemory,
        enableRuPatch: nextRu,
        geminiApiKey: geminiApiKey.trim() || null,
        applyPatchNow,
      });
      setEnableMcpMemory(res.enable_mcp_memory);
      setEnableRuPatch(res.enable_ru_patch);
      setRuPatchStatus(res.ru_patch_status);
      setStatusMsg(
        applyPatchNow
          ? res.enable_ru_patch
            ? "Патч русификации Antigravity IDE применён (перезапустите IDE)"
            : "Патч русификации откачен"
          : "Настройки MCP-памяти и AI сохранены"
      );
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка настроек AI/RU: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleOpenHandoff(name: string, conversationId?: string) {
    try {
      const convs = await invoke<ConversationSummary[]>(
        "list_profile_handoff_conversations",
        { name }
      );
      setHandoffConversations(convs);
      const targetConvId =
        conversationId ?? convs[0]?.conversation_id ?? undefined;
      const other = profiles.find((p) => p.name !== name);
      const nextTarget = other ? other.name : "";
      setHandoffTargetProfile(nextTarget);
      const defaultFmt: "native" | "neutral" =
        other && other.engine !== "antigravity" ? "neutral" : "native";
      setHandoffFormat(defaultFmt);
      setHandoffLinkSsh(false);
      const bundle = await invoke<HandoffBundle>("build_profile_handoff", {
        name,
        conversationId: targetConvId ?? null,
        format: defaultFmt,
      });
      setHandoffData(bundle);
    } catch (err) {
      setStatusMsg(`Ошибка сборки эстафеты: ${String(err)}`);
    }
  }

  async function handleSelectHandoffConversation(convId: string) {
    if (!handoffData) return;
    try {
      const bundle = await invoke<HandoffBundle>("build_profile_handoff", {
        name: handoffData.profile_name,
        conversationId: convId,
        format: handoffFormat,
      });
      setHandoffData(bundle);
    } catch (err) {
      setStatusMsg(`Ошибка загрузки ветки: ${String(err)}`);
    }
  }

  async function handleSwitchHandoffFormat(fmt: "native" | "neutral") {
    setHandoffFormat(fmt);
    if (!handoffData) return;
    try {
      const bundle = await invoke<HandoffBundle>("build_profile_handoff", {
        name: handoffData.profile_name,
        conversationId: handoffData.conversation_id ?? null,
        format: fmt,
      });
      setHandoffData(bundle);
    } catch (err) {
      setStatusMsg(`Ошибка смены формата эстафеты: ${String(err)}`);
    }
  }

  async function handleQuickSwitchAccount() {
    if (!handoffData || !handoffTargetProfile) return;
    setBusy(true);
    try {
      await navigator.clipboard.writeText(handoffData.prompt);
      if (handoffCloseSource) {
        manualStopRef.current.add(handoffData.profile_name);
      }
      const msg = await invoke<string>("quick_switch_account", {
        sourceProfile: handoffData.profile_name,
        targetProfile: handoffTargetProfile,
        conversationId: handoffData.conversation_id ?? null,
        copyBranch: handoffCopyBranch,
        closeSource: handoffCloseSource,
        linkSsh: handoffLinkSsh,
      });
      setStatusMsg(`${msg} (конспект скопирован в буфер — вставьте через Ctrl+V)`);
      setHandoffData(null);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка смены аккаунта: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleCompressHandoffWithGemini() {
    if (!handoffData || !geminiApiKey.trim()) return;
    setHandoffCompressing(true);
    try {
      const resp = await fetch(
        `https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key=${encodeURIComponent(
          geminiApiKey.trim()
        )}`,
        {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            contents: [
              {
                parts: [
                  {
                    text:
                      "Сделай максимально компактный, но точный конспект для переноса диалога на другой аккаунт IDE (сохрани ключевые файлы, принятые решения, ошибки и следующий шаг). Ответь на русском языке:\n\n" +
                      handoffData.prompt,
                  },
                ],
              },
            ],
          }),
        }
      );
      if (!resp.ok) {
        throw new Error(`HTTP ${resp.status}`);
      }
      const json = (await resp.json()) as {
        candidates?: { content?: { parts?: { text?: string }[] } }[];
      };
      const compressed =
        json.candidates?.[0]?.content?.parts?.[0]?.text?.trim() ?? "";
      if (!compressed) {
        throw new Error("Пустой ответ от Gemini API");
      }
      setHandoffData({ ...handoffData, prompt: compressed });
      setStatusMsg("Контекст сжат через Gemini API (0% квоты IDE)");
    } catch (err) {
      setStatusMsg(`Ошибка сжатия Gemini API: ${String(err)}`);
    } finally {
      setHandoffCompressing(false);
    }
  }

  async function handleCopyConversationFiles() {
    if (
      !handoffData ||
      !handoffTargetProfile ||
      !handoffData.conversation_id
    ) {
      return;
    }
    try {
      const count = await invoke<number>("copy_profile_conversation", {
        sourceProfile: handoffData.profile_name,
        targetProfile: handoffTargetProfile,
        conversationId: handoffData.conversation_id,
      });
      setStatusMsg(
        `Ветка скопирована в "${handoffTargetProfile}" (файлов: ${count}). Перезапустите целевой Antigravity, чтобы она появилась в списке.`
      );
      setHandoffData(null);
    } catch (err) {
      setStatusMsg(`Ошибка копирования ветки: ${String(err)}`);
    }
  }

  async function handleCopyHandoffAndSwitch() {
    if (!handoffData) return;
    try {
      await navigator.clipboard.writeText(handoffData.prompt);
      if (handoffTargetProfile) {
        const target = profiles.find((p) => p.name === handoffTargetProfile);
        if (target && target.pid !== null) {
          await handleFocus(target.name);
        } else if (target) {
          await handleLaunch(target.name);
        }
        setStatusMsg(
          `Контекст скопирован в буфер, переключено на "${handoffTargetProfile}" — вставьте через Ctrl+V в новый чат`
        );
      } else {
        setStatusMsg("Контекст эстафеты скопирован в буфер обмена");
      }
      setHandoffData(null);
    } catch (err) {
      setStatusMsg(`Не удалось скопировать контекст: ${String(err)}`);
    }
  }

  async function handlePickFolder() {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === "string") {
      setNewProject(selected);
    }
  }

  async function handlePickBrowser() {
    const selected = await open({
      directory: false,
      multiple: false,
      filters: [{ name: "Программы (.exe)", extensions: ["exe"] }],
    });
    if (typeof selected === "string") {
      setNewBrowserPath(selected);
    }
  }

  async function handleAddProfile(e: FormEvent) {
    e.preventDefault();
    if (!newName.trim()) return;
    setBusy(true);
    try {
      await invoke("save_profile", {
        input: {
          originalName: editingOriginalName,
          name: newName.trim(),
          engine: newEngine,
          mode: newMode,
          titlebarColor: newColor,
          defaultProject: newProject,
          chromeProfile: newChromeProfile.trim() || null,
          browserPath: newBrowserPath.trim() || null,
          antidetectProvider: newProfileProvider || null,
          mostloginProfileId: newMostLoginId.trim() || null,
          proxy: newProxyMode === "manual" ? newProxy.trim() || null : null,
          proxyId: newProxyMode === "pool" ? newProxyId || null : null,
          customCommand: newCustomCommand.trim() || null,
          extraEnv: newExtraEnv.trim() || null,
          tags: newTags
            .split(",")
            .map((t) => t.trim())
            .filter(Boolean),
        },
      });
      setStatusMsg(
        editingOriginalName
          ? `Профиль "${newName.trim()}" обновлён`
          : `Профиль "${newName.trim()}" сохранён`
      );
      setEditingOriginalName(null);
      setNewName("");
      setNewBrowserPath("");
      setNewProfileProvider("");
      setNewMostLoginId("");
      setNewProxy("");
      setNewProxyId("");
      setNewTags("");
      setShowProfileModal(false);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка сохранения: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleDelete(name: string) {
    setBusy(true);
    try {
      await invoke("delete_profile", { name });
      setStatusMsg(`Профиль "${name}" удалён`);
      await refresh();
    } catch (err) {
      setStatusMsg(`Ошибка удаления: ${String(err)}`);
    } finally {
      setBusy(false);
    }
  }

  async function handleToggleAutostart() {
    try {
      const next = !autostart;
      await invoke("set_autostart", { enabled: next });
      setAutostart(next);
    } catch (err) {
      setStatusMsg(`Ошибка автозапуска: ${String(err)}`);
    }
  }

  async function handleToggleInterceptOauth() {
    try {
      const next = !interceptOauth;
      await invoke("set_intercept_oauth", { enabled: next });
      setInterceptOauth(next);
      setStatusMsg(
        next
          ? "Перехват OAuth включён (применится при следующем запуске профиля)"
          : "Перехват OAuth отключён (применится при следующем запуске профиля)"
      );
    } catch (err) {
      setStatusMsg(`Ошибка настройки перехвата OAuth: ${String(err)}`);
    }
  }

  async function handleOpenReleases() {
    try {
      await invoke("open_releases");
    } catch (err) {
      setStatusMsg(`Не удалось открыть страницу релизов: ${String(err)}`);
    }
  }

  const duplicateRunningProxies = (() => {
    const counts = new Map<string, number>();
    for (const p of profiles) {
      if (p.pid !== null && p.proxy && p.proxy.trim()) {
        const key = p.proxy.trim().toLowerCase();
        counts.set(key, (counts.get(key) ?? 0) + 1);
      }
    }
    const dups = new Set<string>();
    for (const [k, c] of counts.entries()) {
      if (c > 1) dups.add(k);
    }
    return dups;
  })();

  const allTags = (() => {
    const set = new Set<string>();
    for (const p of profiles) {
      for (const t of p.tags ?? []) {
        if (t.trim()) set.add(t.trim());
      }
    }
    return Array.from(set).sort((a, b) => a.localeCompare(b, "ru"));
  })();

  const filteredProfiles = profiles
    .filter((p) => {
      if (selectedTag && !(p.tags ?? []).includes(selectedTag)) {
        return false;
      }
      const q = profileFilter.trim().toLowerCase();
      if (!q) return true;
      return (
        p.name.toLowerCase().includes(q) ||
        p.default_project.toLowerCase().includes(q) ||
        (p.proxy_display ?? "").toLowerCase().includes(q) ||
        (p.tags ?? []).some((t) => t.toLowerCase().includes(q))
      );
    })
    .slice()
    .sort((a, b) => {
      if (profileSort === "running") {
        const ar = a.pid !== null ? 0 : 1;
        const br = b.pid !== null ? 0 : 1;
        if (ar !== br) return ar - br;
        return a.name.localeCompare(b.name, "ru");
      }
      if (profileSort === "name") {
        return a.name.localeCompare(b.name, "ru");
      }
      return 0;
    });

  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        setShowCmdPalette(false);
        setOpenMenuFor(null);
        setShowProfileModal(false);
        setShowSystemImport(false);
        setShowAbout(false);
        setHandoffData(null);
        return;
      }
      if (e.ctrlKey && !e.altKey && !e.metaKey && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCmdQuery("");
        setShowCmdPalette((prev) => !prev);
        return;
      }
      if (!e.ctrlKey || e.altKey || e.shiftKey || e.metaKey) return;
      const num = Number(e.key);
      if (num >= 1 && num <= 9) {
        const target = filteredProfiles[num - 1];
        if (!target) return;
        e.preventDefault();
        if (target.pid !== null) {
          void handleFocus(target.name);
        } else {
          void handleLaunch(target.name);
        }
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  const combinedWorkspaces = (() => {
    const byPath = new Map<
      string,
      {
        id: string | null;
        name: string;
        path: string;
        memory_scope: string;
        note: string | null;
        profiles: ProfileStatus[];
      }
    >();
    for (const w of workspaces) {
      const norm = w.path.trim().toLowerCase();
      byPath.set(norm, {
        id: w.id,
        name: w.name,
        path: w.path,
        memory_scope: w.memory_scope,
        note: w.note,
        profiles: [],
      });
    }
    for (const p of profiles) {
      const norm = p.default_project.trim().toLowerCase();
      const existing = byPath.get(norm);
      if (existing) {
        existing.profiles.push(p);
      } else {
        const label =
          p.default_project.split(/[/\\]/).filter(Boolean).pop() ||
          p.default_project;
        byPath.set(norm, {
          id: null,
          name: label,
          path: p.default_project,
          memory_scope: label.toLowerCase(),
          note: "Автообнаружен из профиля",
          profiles: [p],
        });
      }
    }
    return Array.from(byPath.values());
  })();

  const runningCount = profiles.filter((p) => p.pid !== null).length;
  const total5hTurns = profiles.reduce((acc, p) => acc + p.recent_turns_5h, 0);
  const hasProxyIssue =
    duplicateRunningProxies.size > 0 ||
    Object.values(proxyStatuses).some((s) => !s.ok) ||
    Object.values(proxyPoolStatuses).some((s) => !s.ok);

  useEffect(() => {
    if (!watchMode) return;
    const timer = setInterval(() => {
      const runningWithProxy = profiles.filter(
        (p) => p.pid !== null && p.proxy && p.proxy.trim()
      );
      for (const p of runningWithProxy) {
        void invoke<ProxyTestResult>("test_proxy_connection", {
          proxy: p.proxy!.trim(),
        })
          .then((res) => {
            const cityPart = res.city ? `, ${res.city}` : "";
            setProxyStatuses((prev) => ({
              ...prev,
              [p.name]: {
                ok: true,
                text: `${res.ip} · ${res.country_code}${cityPart} · ${res.latency_ms} мс`,
              },
            }));
          })
          .catch((err) => {
            const errStr = String(err);
            setProxyStatuses((prev) => ({
              ...prev,
              [p.name]: { ok: false, text: errStr },
            }));
            notifyUser(`Упал прокси у "${p.name}"`, errStr);
          });
      }
    }, 120_000);
    return () => clearInterval(timer);
  }, [watchMode, profiles]);

  function renderProfileActions(p: ProfileStatus) {
    const isRunning = p.pid !== null;
    const isTestingThis = testingKey === `card:${p.name}`;
    const cardMeta = providerMeta(p.antidetect_provider ?? provider);
    const menuOpen = openMenuFor === p.name;
    return (
      <div className="card-actions">
        {isRunning ? (
          <button
            className="btn-danger"
            onClick={() => handleStop(p.name)}
            disabled={busy}
            title="Остановить запущенный процесс Antigravity для этого профиля"
          >
            Стоп
          </button>
        ) : (
          <button
            className="btn-primary"
            onClick={() => handleLaunch(p.name)}
            disabled={busy}
            title="Запустить изолированное окно Antigravity для этого профиля"
          >
            Запуск
          </button>
        )}
        <button
          onClick={() => handleOpenBrowser(p)}
          disabled={busy}
          title={
            p.mostlogin_profile_id
              ? `Открыть привязанный профиль через ${cardMeta.label} Local API`
              : "Открыть выбранный браузер (или Chrome/Edge по умолчанию)"
          }
        >
          {p.mostlogin_profile_id ? cardMeta.label : "Браузер"}
        </button>
        <button
          type="button"
          className="btn-ghost"
          onClick={() => handleOpenHandoff(p.name)}
          disabled={busy}
          title="Закончились кредиты? Перенести контекст/ветку на другой аккаунт или движок"
        >
          Эстафета
        </button>
        <div className="menu-wrap">
          <button
            type="button"
            className="btn-ghost menu-trigger"
            onClick={(e) => {
              e.stopPropagation();
              setOpenMenuFor(menuOpen ? null : p.name);
            }}
            disabled={busy}
            title="Дополнительные действия для профиля"
          >
            ⋮
          </button>
          {menuOpen && (
            <>
              <div
                className="menu-backdrop"
                onClick={(e) => {
                  e.stopPropagation();
                  setOpenMenuFor(null);
                }}
              />
              <div
                className="menu-dropdown"
                onClick={(e) => e.stopPropagation()}
              >
                <div
                  style={{
                    fontSize: 13,
                    fontWeight: 600,
                    color: "#94a3b8",
                    padding: "4px 10px 6px",
                    borderBottom: "1px solid #232c3d",
                    marginBottom: 4,
                  }}
                >
                  Профиль: {p.name} ({engineLabel(p.engine ?? "antigravity")})
                </div>
                {isRunning && (
                <button
                  type="button"
                  onClick={() => {
                    setOpenMenuFor(null);
                    handleFocus(p.name);
                  }}
                  title="Переключиться к открытому окну этого профиля"
                >
                  Фокус на окне
                </button>
              )}
              {p.mostlogin_profile_id && (
                <button
                  type="button"
                  onClick={() => {
                    setOpenMenuFor(null);
                    handleCloseMostLogin(p.name);
                  }}
                  title={`Закрыть окно этого профиля в ${cardMeta.label}`}
                >
                  Закрыть {cardMeta.label}
                </button>
              )}
              {p.proxy && (
                <button
                  type="button"
                  onClick={() => {
                    setOpenMenuFor(null);
                    handleTestProxy(p.proxy!, `card:${p.name}`, p.name, p.name);
                  }}
                  disabled={testingKey !== null}
                  title="Проверить подключение, внешний IP и страну прокси"
                >
                  {isTestingThis ? "Проверка прокси..." : "Тест прокси"}
                </button>
              )}
              <button
                type="button"
                onClick={() => {
                  setOpenMenuFor(null);
                  handleOpenHandoff(p.name);
                }}
                title="Быстрая смена аккаунта или передача контекста в другой движок"
              >
                Сменить аккаунт / Эстафета
              </button>
              {p.ssh_status === "none" ? (
                <button
                  type="button"
                  onClick={() => {
                    setOpenMenuFor(null);
                    void handleConnectSsh(p.name);
                  }}
                  title="Вручную подключить ваш SSH-ключ (~/.ssh) к этому профилю для git push на GitHub"
                >
                  Подключить SSH (GitHub)
                </button>
              ) : (
                <button
                  type="button"
                  onClick={() => {
                    setOpenMenuFor(null);
                    void handleDisconnectSsh(p.name);
                  }}
                  title="Убрать доступ к SSH-ключу (~/.ssh) из этого профиля"
                >
                  Отключить SSH ({p.ssh_status})
                </button>
              )}
              <button
                type="button"
                onClick={() => {
                  setOpenMenuFor(null);
                  handleClearCache(p.name);
                }}
                title="Очистить кэш Chromium/Electron без потери авторизации"
              >
                Очистить кэш
              </button>
              <button
                type="button"
                onClick={() => {
                  setOpenMenuFor(null);
                  handleDuplicateProfile(p);
                }}
                title="Создать копию профиля в форме"
              >
                Дублировать профиль
              </button>
              <button
                type="button"
                onClick={() => {
                  setOpenMenuFor(null);
                  handleEditProfile(p);
                }}
                title="Изменить имя, прокси, папку или настройки профиля"
              >
                Редактировать
              </button>
                <button
                  type="button"
                  className="danger"
                  onClick={() => {
                    setOpenMenuFor(null);
                    handleDelete(p.name);
                  }}
                  title="Удалить профиль из списка AntiPod"
                >
                  Удалить профиль
                </button>
              </div>
            </>
          )}
        </div>
      </div>
    );
  }

  return (
    <div className="v3-app">
      {/* Top Bar */}
      <header className="v3-topbar">
        <div className="v3-brand">
          <h1>AntiPod v3</h1>
          <span className="v3-ram-pill" title="Суммарное ОЗУ запущенных окон">
            {totalRamMb} MB
          </span>
        </div>

        <button
          type="button"
          className="v3-cmd-trigger"
          onClick={() => {
            setCmdQuery("");
            setShowCmdPalette(true);
          }}
          title="Быстрый поиск по профилям, проектам, прокси и командам (Ctrl+K)"
        >
          <span>Поиск по проектам, профилям, памяти...</span>
          <span className="v3-kbd">Ctrl+K</span>
        </button>

        <div className="v3-topbar-right">
          {updateInfo?.hasUpdate ? (
            <button
              type="button"
              className="v3-health-pill info"
              onClick={() => setShowAbout(true)}
              title="Нажмите, чтобы обновить AntiPod в 1 клик"
            >
              ● Обновление v{updateInfo.latest}
            </button>
          ) : hasProxyIssue ? (
            <button
              type="button"
              className="v3-health-pill warn"
              onClick={() => handleSelectSection("proxies")}
              title="Обнаружен общий прокси у запущенных профилей или ошибка проверки"
            >
              ● Проверьте прокси
            </button>
          ) : (
            <button
              type="button"
              className="v3-health-pill ok"
              onClick={() => handleSelectSection("engines")}
              title="Все сервисы и прокси в норме"
            >
              ● ОК · {runningCount} актив.
            </button>
          )}
          <button
            type="button"
            className="btn-ghost"
            onClick={handleHideToTray}
            title="Свернуть окно в системный трей (крестик × закрывает программу полностью)"
          >
            В трей
          </button>
          <button
            type="button"
            className="btn-info"
            onClick={() => setShowAbout(true)}
            title="О программе и обновления"
          >
            ⓘ
          </button>
        </div>
      </header>

      <div className="v3-body">
        {/* Left Compact Navigation Rail */}
        <aside className="v3-rail">
          <div className="v3-nav-group">
            <button
              type="button"
              className={`v3-nav-item ${v3Section === "workspaces" ? "active" : ""}`}
              onClick={() => handleSelectSection("workspaces")}
              title="Рабочие папки проектов, привязанные аккаунты и память"
            >
              <span>Проекты</span>
              <span className="v3-nav-count">{combinedWorkspaces.length}</span>
            </button>
            <button
              type="button"
              className={`v3-nav-item ${v3Section === "engines" ? "active" : ""}`}
              onClick={() => handleSelectSection("engines")}
              title="Аккаунты и движки (Antigravity, прокси, теги)"
            >
              <span>Исполнители</span>
              <span className="v3-nav-count">{profiles.length}</span>
            </button>
            <button
              type="button"
              className={`v3-nav-item ${v3Section === "proxies" ? "active" : ""}`}
              onClick={() => handleSelectSection("proxies")}
              title="Общий пул прокси: добавление, проверка и привязка к профилям"
            >
              <span>Прокси</span>
              <span className="v3-nav-count">{proxyPool.length}</span>
            </button>
            <button
              type="button"
              className={`v3-nav-item ${v3Section === "team" ? "active" : ""}`}
              onClick={() => {
                handleSelectSection("team");
                void handleLoadBrief(taskScope);
                if (wtRepoPath.trim()) {
                  void handleLoadWorktrees(wtRepoPath);
                }
              }}
              title="Команда 2.0: слоты агентов, Kanban задач, граф Git Worktree и светофор файлов"
            >
              <span>Команда</span>
              <span className="v3-nav-count">
                {agentTasks.filter((t) => t.status !== "done").length}
              </span>
            </button>
            <button
              type="button"
              className={`v3-nav-item ${v3Section === "memory" ? "active" : ""}`}
              onClick={() => handleSelectSection("memory")}
              title="SQLite FTS5 поиск по чатам, карточки antipod-memory и Эстафета"
            >
              <span>Память</span>
              <span className="v3-nav-count">{memoryCards.length}</span>
            </button>
            <button
              type="button"
              className={`v3-nav-item ${v3Section === "store" ? "active" : ""}`}
              onClick={() => handleSelectSection("store")}
              title="Каталог скиллов (SKILL.md) и MCP-серверов"
            >
              <span>Store</span>
              <span className="v3-nav-count">{storeItems.length}</span>
            </button>
            <button
              type="button"
              className={`v3-nav-item ${v3Section === "activity" ? "active" : ""}`}
              onClick={() => handleSelectSection("activity")}
              title="Статистика 5ч активности и журнал событий"
            >
              <span>Активность</span>
              <span className="v3-nav-count">{logs.length}</span>
            </button>
          </div>

          <div className="v3-nav-group">
            <button
              type="button"
              className={`v3-nav-item ${v3Section === "settings" ? "active" : ""}`}
              onClick={() => handleSelectSection("settings")}
              title="RU-патч, Антидетект API, Автообновление Antigravity, Бэкап"
            >
              <span>Настройки</span>
              <span className="v3-nav-count">⚙</span>
            </button>
          </div>
        </aside>

        {/* Main Workspace Area */}
        <main className="v3-main">
          {statusMsg && <div className="status">{statusMsg}</div>}

          {/* 1. WORKSPACES SECTION */}
          {v3Section === "workspaces" && (
            <>
              <div className="v3-section-head">
                <div>
                  <h2>Проекты (Workspaces)</h2>
                  <p className="v3-section-sub">
                    Рабочие папки, области памяти <code>antipod-memory</code> и
                    привязанные исполнители
                  </p>
                </div>
              </div>

              <form className="panel-box" onSubmit={handleSaveWorkspace}>
                <h3>
                  {editingWsId
                    ? "Редактировать проект"
                    : "+ Закрепить проект"}
                </h3>
                <div className="form-row">
                  <input
                    type="text"
                    value={wsName}
                    onChange={(e) => setWsName(e.target.value)}
                    placeholder="Название проекта (напр. AntiPod)"
                    required
                  />
                  <input
                    type="text"
                    value={wsScope}
                    onChange={(e) => setWsScope(e.target.value)}
                    placeholder="Область памяти (scope)"
                  />
                  <input
                    type="text"
                    value={wsNote}
                    onChange={(e) => setWsNote(e.target.value)}
                    placeholder="Заметка (опц.)"
                  />
                </div>
                <div className="form-row">
                  <input
                    type="text"
                    value={wsPath}
                    onChange={(e) => setWsPath(e.target.value)}
                    placeholder="Путь к папке на диске"
                    required
                  />
                  <button type="button" onClick={handlePickWorkspaceFolder}>
                    Выбрать папку
                  </button>
                  <button type="submit" className="btn-primary" disabled={busy}>
                    {editingWsId ? "Обновить" : "Сохранить проект"}
                  </button>
                  {editingWsId && (
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() => {
                        setEditingWsId(null);
                        setWsName("");
                        setWsPath("");
                        setWsScope("global");
                        setWsNote("");
                      }}
                    >
                      Отмена
                    </button>
                  )}
                </div>
              </form>

              <section className="grid">
                {combinedWorkspaces.map((ws) => (
                  <div className="card" key={ws.path}>
                    <div className="card-head">
                      <div className="card-title">
                        <strong>{ws.name}</strong>
                        <span className="badge">scope: {ws.memory_scope}</span>
                      </div>
                      <span className="pill stopped">
                        Профилей: {ws.profiles.length}
                      </span>
                    </div>
                    <div className="card-meta">
                      <div className="card-path" title={ws.path}>
                        {ws.path}
                      </div>
                      {ws.note && <div className="card-sub">{ws.note}</div>}
                    </div>
                    <div className="card-actions">
                      {ws.profiles.map((prof) => (
                        <button
                          key={prof.name}
                          type="button"
                          className={
                            prof.pid !== null ? "btn-primary" : undefined
                          }
                          onClick={() =>
                            prof.pid !== null
                              ? handleFocus(prof.name)
                              : handleLaunch(prof.name)
                          }
                          title={
                            prof.pid !== null
                              ? `Фокус на ${prof.name}`
                              : `Запустить ${prof.name}`
                          }
                        >
                          {prof.pid !== null
                            ? `Фокус: ${prof.name}`
                            : `Запуск: ${prof.name}`}
                        </button>
                      ))}
                      {ws.id && (
                        <>
                          <button
                            type="button"
                            className="btn-ghost"
                            onClick={() => {
                              setEditingWsId(ws.id);
                              setWsName(ws.name);
                              setWsPath(ws.path);
                              setWsScope(ws.memory_scope);
                              setWsNote(ws.note ?? "");
                            }}
                          >
                            Изм.
                          </button>
                          <button
                            type="button"
                            className="btn-ghost"
                            onClick={() => handleDeleteWorkspace(ws.id!)}
                          >
                            ×
                          </button>
                        </>
                      )}
                    </div>
                  </div>
                ))}
              </section>
            </>
          )}

          {/* 2. ENGINES / PROFILES SECTION */}
          {v3Section === "engines" && (
            <>
              <div className="v3-section-head">
                <div>
                  <h2>Исполнители ({profiles.length})</h2>
                  <p className="v3-section-sub">
                    Изолированные профили Antigravity · Запущено: {runningCount}{" "}
                    · Ctrl+1..9 быстрый фокус
                  </p>
                </div>
                <div className="toolbar">
                  <button
                    type="button"
                    className="btn-primary"
                    onClick={handleOpenNewProfileModal}
                    disabled={busy}
                    title="Создать новый изолированный профиль"
                  >
                    + Профиль
                  </button>
                  <button
                    type="button"
                    onClick={handleLaunchAll}
                    disabled={busy}
                    title="Запустить все остановленные профили"
                  >
                    Запустить все
                  </button>
                  <button
                    type="button"
                    onClick={handleStopAll}
                    disabled={busy}
                    title="Остановить все активные окна"
                  >
                    Остановить все
                  </button>
                  <button
                    type="button"
                    onClick={handleTestAllProxies}
                    disabled={busy || testingKey !== null}
                    title="Проверить прокси всех профилей"
                  >
                    Тест прокси
                  </button>
                  <button
                    type="button"
                    onClick={() =>
                      handleEnginesViewChange(
                        enginesView === "grid" ? "table" : "grid"
                      )
                    }
                    title="Переключить между карточками и таблицей"
                  >
                    {enginesView === "grid" ? "Таблица" : "Карточки"}
                  </button>
                </div>
              </div>

              <div className="form-row">
                <input
                  type="text"
                  value={profileFilter}
                  onChange={(e) => setProfileFilter(e.target.value)}
                  placeholder="Поиск по имени, тегу, папке или прокси..."
                />
                <select
                  value={profileSort}
                  onChange={(e) =>
                    handleSortChange(e.target.value as ProfileSort)
                  }
                  style={{ maxWidth: 210 }}
                >
                  <option value="running">Сначала запущенные</option>
                  <option value="name">По алфавиту (А–Я)</option>
                  <option value="order">По порядку в файле</option>
                </select>
              </div>

              {allTags.length > 0 && (
                <div className="tag-bar">
                  <button
                    type="button"
                    className={`tag-chip ${selectedTag === "" ? "active" : ""}`}
                    onClick={() => setSelectedTag("")}
                  >
                    Все ({profiles.length})
                  </button>
                  {allTags.map((tag) => (
                    <button
                      key={tag}
                      type="button"
                      className={`tag-chip ${selectedTag === tag ? "active" : ""}`}
                      onClick={() =>
                        setSelectedTag(selectedTag === tag ? "" : tag)
                      }
                    >
                      #{tag}
                    </button>
                  ))}
                </div>
              )}

              {enginesView === "table" ? (
                <div className="profile-table">
                  <div className="profile-table-row head">
                    <span>Профиль</span>
                    <span>Режим</span>
                    <span>Прокси</span>
                    <span>ОЗУ</span>
                    <span>Действия</span>
                  </div>
                  {filteredProfiles.map((p, idx) => {
                    const isRunning = p.pid !== null;
                    const proxyBadge = proxyStatuses[p.name];
                    const hasDuplicateProxy =
                      isRunning &&
                      !!p.proxy &&
                      duplicateRunningProxies.has(p.proxy.trim().toLowerCase());
                    return (
                      <div className="profile-table-row" key={p.name}>
                        <span className="card-title">
                          <span
                            className="color-dot"
                            style={{ backgroundColor: p.titlebar_color }}
                          />
                          <strong title={p.default_project}>{p.name}</strong>
                          {idx < 9 && (
                            <span
                              className="hotkey-badge"
                              title={`Ctrl+${idx + 1} — быстрый фокус или запуск`}
                            >
                              ^{idx + 1}
                            </span>
                          )}
                        </span>
                        <span className="badge">
                          {engineBadge(p.engine ?? "antigravity")}
                          {p.engine === "antigravity" || !p.engine
                            ? ` · ${p.mode.toUpperCase()}`
                            : ""}
                        </span>
                        <span
                          className="card-path"
                          title={proxyBadge?.text || p.proxy_display || "—"}
                        >
                          {proxyBadge
                            ? proxyBadge.ok
                              ? `✓ ${proxyBadge.text}`
                              : `✕ ${proxyBadge.text}`
                            : p.proxy_display ?? "—"}
                          {hasDuplicateProxy ? " · ⚠ общий прокси" : ""}
                        </span>
                        <span className={isRunning ? "pill running" : "pill stopped"}>
                          {isRunning ? `${p.ram_mb ?? 0} MB` : "Стоп"}
                        </span>
                        {renderProfileActions(p)}
                      </div>
                    );
                  })}
                </div>
              ) : (
                <section className="grid">
                  {filteredProfiles.map((p, idx) => {
                    const isRunning = p.pid !== null;
                    const cardMeta = providerMeta(p.antidetect_provider ?? provider);
                    const proxyBadge = proxyStatuses[p.name];
                    const hasDuplicateProxy =
                      isRunning &&
                      !!p.proxy &&
                      duplicateRunningProxies.has(p.proxy.trim().toLowerCase());
                    const linkedPool = p.proxy_id
                      ? proxyPool.find((px) => px.id === p.proxy_id)
                      : undefined;
                    return (
                      <div className="card" key={p.name}>
                        <div className="card-head">
                          <div className="card-title">
                            <span
                              className="color-dot"
                              style={{ backgroundColor: p.titlebar_color }}
                            />
                            <strong>{p.name}</strong>
                            <span
                              className="badge"
                              title={engineLabel(p.engine ?? "antigravity")}
                            >
                              {engineBadge(p.engine ?? "antigravity")}
                              {p.engine === "antigravity" || !p.engine
                                ? ` · ${p.mode.toUpperCase()}`
                                : ""}
                            </span>
                            {p.ssh_status !== "none" && (
                              <span
                                className="badge"
                                title="SSH-ключи подключены к этому профилю"
                              >
                                SSH ✓
                              </span>
                            )}
                            {idx < 9 && (
                              <span
                                className="hotkey-badge"
                                title={`Ctrl+${idx + 1} — быстрый фокус или запуск`}
                              >
                                Ctrl+{idx + 1}
                              </span>
                            )}
                          </div>
                          <span className={isRunning ? "pill running" : "pill stopped"}>
                            {isRunning
                              ? `${p.ram_mb ?? 0} MB · ${p.process_count ?? 1} proc`
                              : "Остановлен"}
                          </span>
                        </div>

                        <div className="card-meta">
                          <div className="card-path" title={p.default_project}>
                            {p.default_project}
                          </div>
                          <div
                            className="card-sub"
                            title="Локальная статистика диалогов и активности за последние 5 часов"
                          >
                            Диалогов: {p.conversations_count} · За 5ч:{" "}
                            <strong>{p.recent_turns_5h} шагов</strong> ·{" "}
                            {formatRelativeTime(p.last_active_at)}
                          </div>
                          {(p.tags ?? []).length > 0 && (
                            <div
                              style={{
                                display: "flex",
                                flexWrap: "wrap",
                                gap: 4,
                                marginTop: 2,
                              }}
                            >
                              {p.tags.map((tag) => (
                                <span key={tag} className="tag-pill">
                                  #{tag}
                                </span>
                              ))}
                            </div>
                          )}
                          <div
                            className="card-sub"
                            title={
                              p.mostlogin_profile_id
                                ? `${cardMeta.label} profileId: ${p.mostlogin_profile_id}`
                                : p.browser_path ??
                                  "Автопоиск: Chrome → Edge → Brave → Firefox"
                            }
                          >
                            Браузер: {formatBrowserLabel(p, mlProfiles, cardMeta.label)}
                            {isRunning ? ` · PID ${p.pid}` : ""}
                          </div>
                          {p.proxy_display && (
                            <div
                              className="card-sub"
                              title="Локальный мост для Antigravity и Chromium-браузеров"
                            >
                              Прокси{linkedPool ? ` [${linkedPool.name}]` : ""}:{" "}
                              {p.proxy_display}
                            </div>
                          )}
                          {proxyBadge && (
                            <div
                              className={
                                proxyBadge.ok ? "proxy-badge ok" : "proxy-badge err"
                              }
                              title={proxyBadge.text}
                            >
                              {proxyBadge.ok
                                ? `✓ ${proxyBadge.text}`
                                : `✕ ${proxyBadge.text}`}
                            </div>
                          )}
                          {hasDuplicateProxy && (
                            <div
                              className="proxy-badge warn"
                              title="Этот же прокси сейчас используется другим запущенным профилем — возможны обрывы или общий IP"
                            >
                              ⚠ Общий прокси с другим запущенным профилем
                            </div>
                          )}
                        </div>

                        {renderProfileActions(p)}
                      </div>
                    );
                  })}
                </section>
              )}
            </>
          )}

          {/* 3. PROXY POOL SECTION */}
          {v3Section === "proxies" && (
            <>
              <div className="v3-section-head">
                <div>
                  <h2>Пул прокси ({proxyPool.length})</h2>
                  <p className="v3-section-sub">
                    Добавляйте рабочие прокси сюда — их можно выбрать в выпадающем
                    списке при создании любого профиля (или ввести вручную)
                  </p>
                </div>
                <div className="toolbar">
                  <button
                    type="button"
                    onClick={handleTestAllPoolEntries}
                    disabled={busy || testingKey !== null || proxyPool.length === 0}
                  >
                    Проверить весь пул
                  </button>
                </div>
              </div>

              <form className="panel-box" onSubmit={handleSaveProxyPool}>
                <h3>
                  {editingPoolId
                    ? "Редактировать прокси в пуле"
                    : "+ Добавить прокси в пул"}
                </h3>
                <div className="form-row">
                  <input
                    type="text"
                    value={poolName}
                    onChange={(e) => setPoolName(e.target.value)}
                    placeholder="Название (напр. US-NewYork-1)"
                    required
                  />
                  <input
                    type="text"
                    value={poolUrl}
                    onChange={(e) => setPoolUrl(e.target.value)}
                    placeholder="http://user:pass@ip:port, socks5://user:pass@ip:port или ip:port:user:pass"
                    required
                  />
                  <input
                    type="text"
                    value={poolNote}
                    onChange={(e) => setPoolNote(e.target.value)}
                    placeholder="Заметка (опц., оплачен до...)"
                  />
                  <button type="submit" className="btn-primary" disabled={busy}>
                    {editingPoolId ? "Обновить" : "Добавить"}
                  </button>
                  {editingPoolId && (
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() => {
                        setEditingPoolId(null);
                        setPoolName("");
                        setPoolUrl("");
                        setPoolNote("");
                      }}
                    >
                      Отмена
                    </button>
                  )}
                </div>
              </form>

              {proxyPool.length === 0 ? (
                <div className="panel-box">
                  <p className="modal-desc" style={{ margin: 0 }}>
                    Пул пока пуст. Добавьте первый прокси выше — и он сразу появится
                    в выборе прокси при настройке профилей.
                  </p>
                </div>
              ) : (
                <section className="grid">
                  {proxyPool.map((item) => {
                    const st = proxyPoolStatuses[item.id];
                    const usedBy = profiles.filter((p) => p.proxy_id === item.id);
                    return (
                      <div className="card" key={item.id}>
                        <div className="card-head">
                          <div className="card-title">
                            <strong>{item.name}</strong>
                          </div>
                          <span className="pill stopped">
                            Профилей: {usedBy.length}
                          </span>
                        </div>
                        <div className="card-meta">
                          <div className="card-sub">{item.masked}</div>
                          {item.note && <div className="card-path">{item.note}</div>}
                          {usedBy.length > 0 && (
                            <div className="card-path">
                              Используют:{" "}
                              {usedBy.map((u) => u.name).join(", ")}
                            </div>
                          )}
                          {st && (
                            <div
                              className={
                                st.ok ? "proxy-badge ok" : "proxy-badge err"
                              }
                            >
                              {st.ok ? `✓ ${st.text}` : `✕ ${st.text}`}
                            </div>
                          )}
                        </div>
                        <div className="card-actions">
                          <button
                            type="button"
                            className="btn-primary"
                            onClick={() => handleTestPoolEntry(item)}
                            disabled={testingKey !== null}
                          >
                            {testingKey === `pool:${item.id}`
                              ? "Проверка..."
                              : "Тест"}
                          </button>
                          <button
                            type="button"
                            onClick={() => {
                              setEditingPoolId(item.id);
                              setPoolName(item.name);
                              setPoolUrl(item.url);
                              setPoolNote(item.note ?? "");
                            }}
                          >
                            Изм.
                          </button>
                          <button
                            type="button"
                            className="btn-ghost"
                            onClick={() => handleDeleteProxyPool(item.id)}
                          >
                            Удалить
                          </button>
                        </div>
                      </div>
                    );
                  })}
                </section>
              )}
            </>
          )}

          {/* 4. TEAM 2.0 ORCHESTRATOR (SQUAD, KANBAN, WORKTREE SVG & FILE GUARD) */}
          {v3Section === "team" && (
            <>
              <div className="v3-section-head">
                <div>
                  <h2>Команда 2.0 — Оркестратор агентов</h2>
                  <p className="v3-section-sub">
                    Баланс квот 5ч, Kanban-очередь MCP (<code>agent_tasks</code>),
                    граф <code>Git Worktree</code> и светофор конфликтов файлов
                  </p>
                </div>
                <div className="toolbar">
                  <button
                    type="button"
                    className="btn-primary"
                    onClick={() => void handleAutoDistributeTasks()}
                    title="Назначить открытые задачи свободным аккаунтам с минимальной нагрузкой за 5ч"
                  >
                    ⚡ Авто-распределить
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      void handleLoadBrief(taskScope);
                      setShowBriefEditor((v) => !v);
                    }}
                    title="Закреплённые цель и правила проекта (передаются агентам через MCP project_brief_get)"
                  >
                    Брифинг проекта
                  </button>
                  <select
                    value={taskAssignee}
                    onChange={(e) => setTaskAssignee(e.target.value)}
                    title="Профиль по умолчанию для ручных действий"
                  >
                    {profiles.map((p) => (
                      <option key={p.name} value={p.name}>
                        Агент: {p.name} [{engineBadge(p.engine ?? "antigravity")}]
                      </option>
                    ))}
                  </select>
                </div>
              </div>

              {(showBriefEditor || briefGoal.trim() !== "") && (
                <div className="panel-box" style={{ padding: "12px 14px" }}>
                  <div className="card-head" style={{ marginBottom: showBriefEditor ? 8 : 0 }}>
                    <div>
                      <strong>Брифинг проекта [{taskScope || "global"}]</strong>
                      {!showBriefEditor && briefGoal && (
                        <span className="card-path" style={{ marginLeft: 8 }}>
                          Цель: {briefGoal}
                          {briefRules ? ` · Правила: ${briefRules}` : ""}
                        </span>
                      )}
                    </div>
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() => setShowBriefEditor((v) => !v)}
                    >
                      {showBriefEditor ? "Свернуть" : "Редактировать"}
                    </button>
                  </div>
                  {showBriefEditor && (
                    <form onSubmit={handleSaveProjectBrief} className="form-grid" style={{ gap: 8 }}>
                      <div className="form-row">
                        <input
                          type="text"
                          value={taskScope}
                          onChange={(e) => {
                            setTaskScope(e.target.value);
                            void handleLoadBrief(e.target.value);
                          }}
                          placeholder="Scope проекта (global / antipod)"
                          style={{ maxWidth: 200 }}
                        />
                        <input
                          type="text"
                          value={briefGoal}
                          onChange={(e) => setBriefGoal(e.target.value)}
                          placeholder="Главная цель проекта (доступна агентам через project_brief_get)..."
                        />
                      </div>
                      <div className="form-row">
                        <input
                          type="text"
                          value={briefRules}
                          onChange={(e) => setBriefRules(e.target.value)}
                          placeholder="Правила, стек и ограничения (например: Rust без unwrap, минимальные правки)..."
                        />
                        <button type="submit" className="btn-primary">
                          Сохранить брифинг
                        </button>
                      </div>
                    </form>
                  )}
                </div>
              )}

              {/* Live Agent Slots */}
              <div className="squad-grid">
                {profiles.map((p) => {
                  const pct = quotaPercent5h(p);
                  const isRunning = p.pid !== null;
                  const activeTasks = agentTasks.filter(
                    (t) =>
                      t.assigned_to === p.name &&
                      (t.status === "claimed" || t.status === "review")
                  );
                  return (
                    <div
                      key={`sq-${p.name}`}
                      className={`squad-card ${isRunning ? "active" : ""}`}
                    >
                      <div className="card-head">
                        <div className="card-title">
                          <span className="engine-badge">
                            {engineBadge(p.engine ?? "antigravity")}
                          </span>
                          <strong>{p.name}</strong>
                        </div>
                        <span className={isRunning ? "pill running" : "pill stopped"}>
                          {isRunning ? "В сети" : "Свободен"}
                        </span>
                      </div>
                      <div className="store-meta-row">
                        <span>{suggestedRoleLabel(p)}</span>
                        <span>Задач: {activeTasks.length}</span>
                      </div>
                      <div className="store-meta-row">
                        <span>Активность 5ч ({p.recent_turns_5h} шагов)</span>
                        <span>{pct}%</span>
                      </div>
                      <div className="quota-track">
                        <div
                          className={`quota-fill ${
                            pct >= 75 ? "high" : pct >= 45 ? "warn" : ""
                          }`}
                          style={{ width: `${Math.max(4, pct)}%` }}
                        />
                      </div>
                      <div className="card-actions" style={{ marginTop: 2 }}>
                        <button
                          type="button"
                          className={isRunning ? "btn-primary" : undefined}
                          onClick={() =>
                            isRunning ? handleFocus(p.name) : handleLaunch(p.name)
                          }
                        >
                          {isRunning ? "Фокус" : "Запуск"}
                        </button>
                        <button
                          type="button"
                          className="btn-ghost"
                          onClick={() => handleOpenHandoff(p.name)}
                        >
                          Эстафета
                        </button>
                      </div>
                    </div>
                  );
                })}
              </div>

              <div className="store-pills" style={{ marginTop: 4 }}>
                <button
                  type="button"
                  className={`store-pill ${teamTab === "board" ? "active" : ""}`}
                  onClick={() => setTeamTab("board")}
                >
                  1. Kanban-доска ({agentTasks.length})
                </button>
                <button
                  type="button"
                  className={`store-pill ${teamTab === "branches" ? "active" : ""}`}
                  onClick={() => {
                    setTeamTab("branches");
                    if (wtRepoPath.trim()) {
                      void handleLoadWorktrees(wtRepoPath);
                    }
                  }}
                >
                  2. Граф Worktree и Светофор ({wtOverlaps.length} конфл.)
                </button>
                <button
                  type="button"
                  className={`store-pill ${teamTab === "pipeline" ? "active" : ""}`}
                  onClick={() => setTeamTab("pipeline")}
                >
                  3. Конвейер эстафеты и Лента ({teamEvents.length})
                </button>
              </div>

              {teamTab === "board" && (
                <>
                  <div className="panel-box">
                    <form onSubmit={handleCreateAgentTask}>
                      <div className="form-row">
                        <input
                          type="text"
                          value={taskTitle}
                          onChange={(e) => setTaskTitle(e.target.value)}
                          placeholder="Новая подзадача для команды..."
                          required
                        />
                        <select
                          value={taskRole}
                          onChange={(e) =>
                            setTaskRole(
                              e.target.value as "arch" | "code" | "review"
                            )
                          }
                          style={{ maxWidth: 190 }}
                        >
                          <option value="arch">Роль: Архитектура</option>
                          <option value="code">Роль: Код / Рутина</option>
                          <option value="review">Роль: Ревью / Тесты</option>
                        </select>
                        <input
                          type="text"
                          value={taskScope}
                          onChange={(e) => setTaskScope(e.target.value)}
                          placeholder="Проект (global)"
                          style={{ maxWidth: 150 }}
                        />
                      </div>
                      <div className="form-row" style={{ marginTop: 8 }}>
                        <input
                          type="text"
                          value={taskDesc}
                          onChange={(e) => setTaskDesc(e.target.value)}
                          placeholder="Критерии приёмки..."
                        />
                        <input
                          type="text"
                          value={taskFiles}
                          onChange={(e) => setTaskFiles(e.target.value)}
                          placeholder="Бронь файлов (напр.: src/App.tsx)"
                        />
                        <input
                          type="text"
                          value={taskBranch}
                          onChange={(e) => setTaskBranch(e.target.value)}
                          placeholder="Ветка (опц.)"
                          style={{ maxWidth: 150 }}
                        />
                        <input
                          type="text"
                          value={taskPipelineNext}
                          onChange={(e) => setTaskPipelineNext(e.target.value)}
                          placeholder="Передать далее -> (профиль)"
                          style={{ maxWidth: 175 }}
                        />
                        <button type="submit" className="btn-primary">
                          + Добавить
                        </button>
                      </div>
                    </form>
                  </div>

                  <div className="kanban-grid">
                    {(
                      [
                        ["open", "Очередь"],
                        ["claimed", "В работе"],
                        ["review", "Ревью / Merge"],
                        ["done", "Готово"],
                      ] as [string, string][]
                    ).map(([colStatus, colLabel]) => {
                      const items = agentTasks.filter(
                        (t) => t.status === colStatus
                      );
                      return (
                        <div className="kanban-col" key={colStatus}>
                          <div className="kanban-col-head">
                            <span>{colLabel}</span>
                            <span className="v3-nav-count">{items.length}</span>
                          </div>
                          {items.length === 0 ? (
                            <div className="card-path" style={{ padding: "12px 4px" }}>
                              Пусто
                            </div>
                          ) : (
                            items.map((t) => {
                              const suggested = pickBestProfileForRole(
                                t.role_tag || "code"
                              );
                              return (
                                <div className="kanban-card" key={t.id}>
                                  <div className="card-head">
                                    <strong>
                                      #{t.id} {t.title}
                                    </strong>
                                    <span className="perm-chip">
                                      {t.role_tag || "code"}
                                    </span>
                                  </div>
                                  <div className="store-meta-row">
                                    <span>
                                      {t.assigned_to
                                        ? `Агент: ${t.assigned_to}`
                                        : `Scope: ${t.scope}`}
                                    </span>
                                    {t.branch_name && <code>{t.branch_name}</code>}
                                  </div>
                                  {t.description && (
                                    <div className="card-sub">{t.description}</div>
                                  )}
                                  {t.claimed_files && (
                                    <div className="card-path">
                                      Бронь: {t.claimed_files}
                                    </div>
                                  )}
                                  {t.result_summary && (
                                    <div className="proxy-badge ok">
                                      {t.result_summary}
                                    </div>
                                  )}
                                  {colStatus !== "done" && (
                                    <input
                                      type="text"
                                      value={taskSummaryDrafts[t.id] ?? ""}
                                      onChange={(e) =>
                                        setTaskSummaryDrafts((prev) => ({
                                          ...prev,
                                          [t.id]: e.target.value,
                                        }))
                                      }
                                      placeholder="Итог / комментарий..."
                                      style={{ fontSize: 11.5, padding: "4px 7px" }}
                                    />
                                  )}
                                  <div className="card-actions">
                                    {colStatus === "open" && (
                                      <button
                                        type="button"
                                        className="btn-primary"
                                        onClick={() =>
                                          void handleClaimAgentTask(
                                            t.id,
                                            suggested?.name
                                          )
                                        }
                                        title={
                                          suggested
                                            ? `Назначить оптимальному профилю: ${suggested.name}`
                                            : "Взять в работу"
                                        }
                                      >
                                        Взять ({suggested?.name ?? taskAssignee})
                                      </button>
                                    )}
                                    {colStatus === "claimed" && (
                                      <button
                                        type="button"
                                        className="btn-primary"
                                        onClick={() =>
                                          void handleMoveTaskStage(
                                            t.id,
                                            "review",
                                            taskSummaryDrafts[t.id]
                                          )
                                        }
                                      >
                                        На ревью →
                                      </button>
                                    )}
                                    {(colStatus === "claimed" ||
                                      colStatus === "review") && (
                                      <button
                                        type="button"
                                        onClick={() =>
                                          void handleCompleteAgentTask(t.id)
                                        }
                                      >
                                        Готово ✓
                                      </button>
                                    )}
                                    {(t.pipeline_next || t.assigned_to) && (
                                      <button
                                        type="button"
                                        className="btn-ghost"
                                        onClick={() => {
                                          if (t.pipeline_next) {
                                            setHandoffTargetProfile(t.pipeline_next);
                                          }
                                          void handleOpenHandoff(
                                            t.assigned_to ||
                                              taskAssignee ||
                                              profiles[0]?.name ||
                                              ""
                                          );
                                        }}
                                        title="Передать эстафету следующему профилю"
                                      >
                                        Эстафета
                                      </button>
                                    )}
                                    <button
                                      type="button"
                                      className="btn-ghost"
                                      onClick={() =>
                                        void handleDeleteAgentTask(t.id)
                                      }
                                    >
                                      ×
                                    </button>
                                  </div>
                                </div>
                              );
                            })
                          )}
                        </div>
                      );
                    })}
                  </div>
                </>
              )}

              {teamTab === "branches" && (
                <div className="panel-box">
                  <h3>Топология Git Worktree, Светофор файлов и Merge</h3>
                  <div className="form-row">
                    <select
                      value={wtRepoPath}
                      onChange={(e) => {
                        setWtRepoPath(e.target.value);
                        void handleLoadWorktrees(e.target.value);
                      }}
                    >
                      <option value="">-- Выберите проект --</option>
                      {combinedWorkspaces.map((ws) => (
                        <option key={ws.path} value={ws.path}>
                          {ws.name} — {ws.path}
                        </option>
                      ))}
                    </select>
                    <input
                      type="text"
                      value={wtRepoPath}
                      onChange={(e) => setWtRepoPath(e.target.value)}
                      placeholder="Путь к Git-репозиторию"
                    />
                    <button
                      type="button"
                      className="btn-primary"
                      onClick={() => void handleLoadWorktrees()}
                      disabled={!wtRepoPath.trim() || wtLoading}
                    >
                      {wtLoading ? "Сканирование..." : "Проверить ветки"}
                    </button>
                  </div>

                  {/* SVG Topology */}
                  {worktrees.length > 0 && (
                    <div className="wt-svg-wrap" style={{ marginTop: 10 }}>
                      <svg
                        viewBox={`0 0 680 ${Math.max(110, 44 + worktrees.length * 44)}`}
                        style={{ width: "100%", minWidth: 480, height: "auto" }}
                      >
                        <line
                          x1="36"
                          y1="30"
                          x2="635"
                          y2="30"
                          stroke="#64748b"
                          strokeWidth="3"
                          strokeDasharray="5 4"
                        />
                        <circle cx="62" cy="30" r="6" fill="#22c55e" />
                        <circle cx="595" cy="30" r="6" fill="#22c55e" />
                        <text
                          x="45"
                          y="18"
                          fill="#e2e8f0"
                          fontSize="12"
                          fontWeight="600"
                        >
                          {worktrees.find((w) => w.is_main)?.branch ?? "main"} (базовая)
                        </text>
                        {worktrees
                          .filter((w) => !w.is_main)
                          .map((wt, idx) => {
                            const y = 76 + idx * 44;
                            const hasConflict = wtOverlaps.some((o) =>
                              o.branches.includes(wt.branch)
                            );
                            const stroke = hasConflict
                              ? "#f59e0b"
                              : wt.dirty_files > 0
                              ? "#38bdf8"
                              : "#22c55e";
                            return (
                              <g key={wt.path}>
                                <path
                                  d={`M ${95 + idx * 35} 30 C ${125 + idx * 35} 30, ${125 + idx * 35} ${y}, ${165 + idx * 35} ${y} L 520 ${y}`}
                                  fill="none"
                                  stroke={stroke}
                                  strokeWidth="2.5"
                                />
                                <circle cx={230 + idx * 35} cy={y} r="5" fill={stroke} />
                                <text
                                  x={175 + idx * 35}
                                  y={y - 8}
                                  fill="#e2e8f0"
                                  fontSize="12"
                                  fontWeight="600"
                                >
                                  {wt.branch} · +{wt.ahead_commits} комм. · файлов:{" "}
                                  {wt.changed_files.length}
                                  {hasConflict ? " (пересечение!)" : ""}
                                </text>
                              </g>
                            );
                          })}
                      </svg>
                    </div>
                  )}

                  {/* File Overlap & Lock Guard */}
                  {(wtOverlaps.length > 0 || fileLocks.length > 0) && (
                    <div className="overlap-box" style={{ marginTop: 10 }}>
                      <strong>Светофор пересечения файлов и бронь агентов:</strong>
                      {wtOverlaps.map((ov) => (
                        <div key={ov.file}>
                          ⚠ <code>{ov.file}</code> изменён сразу в ветках:{" "}
                          <strong>{ov.branches.join(", ")}</strong> — влейте первую
                          ветку и обновите вторую перед Merge.
                        </div>
                      ))}
                      {fileLocks.map((lk) => (
                        <div key={lk.task_id}>
                          🔒 Задача #{lk.task_id} ({lk.assigned_to}):{" "}
                          <code>{lk.files.join(", ")}</code>
                        </div>
                      ))}
                    </div>
                  )}

                  <div className="form-row" style={{ marginTop: 8 }}>
                    <label className="toggle">
                      <input
                        type="checkbox"
                        checked={wtRemoveAfterMerge}
                        onChange={(e) => setWtRemoveAfterMerge(e.target.checked)}
                      />
                      <span>Удалять worktree и ветку после успешного Merge</span>
                    </label>
                  </div>

                  <div className="log-list" style={{ marginTop: 10 }}>
                    {worktrees.length === 0 ? (
                      <div>
                        Нет активных worktree (выберите Git-репозиторий и нажмите
                        «Проверить ветки»).
                      </div>
                    ) : (
                      worktrees.map((wt) => (
                        <div key={wt.path} className="search-hit">
                          <div className="card-head">
                            <div>
                              <strong>{wt.branch}</strong>{" "}
                              <span className="card-path">[{wt.head}]</span>{" "}
                              {wt.is_main && (
                                <span className="pill stopped">Основной</span>
                              )}
                            </div>
                            <div>
                              {wt.dirty_files > 0 && (
                                <span className="pill warn">
                                  Несохранённых: {wt.dirty_files}
                                </span>
                              )}{" "}
                              {!wt.is_main && (
                                <span className="pill running">
                                  +{wt.ahead_commits} комм. · {wt.changed_files.length} файл.
                                </span>
                              )}
                            </div>
                          </div>
                          <div className="card-path">{wt.path}</div>
                          {wt.changed_files.length > 0 && (
                            <div className="store-perms" style={{ marginTop: 4 }}>
                              {wt.changed_files.slice(0, 8).map((cf) => (
                                <span key={cf} className="perm-chip">
                                  {cf}
                                </span>
                              ))}
                            </div>
                          )}
                          {!wt.is_main && (
                            <div className="card-actions" style={{ marginTop: 6 }}>
                              <button
                                type="button"
                                className="btn-primary"
                                disabled={busy || wt.dirty_files > 0}
                                onClick={() => void handleMergeWorktree(wt)}
                              >
                                Merge «{wt.branch}» в основную
                              </button>
                            </div>
                          )}
                        </div>
                      ))
                    )}
                  </div>
                </div>
              )}

              {teamTab === "pipeline" && (
                <>
                  <div className="panel-box">
                    <h3>Конвейер эстафеты (автоматика стадий команды)</h3>
                    <div className="pipeline-grid">
                      {(
                        [
                          [
                            "1. План и Бриф",
                            agentTasks.some((t) => t.role_tag === "arch" && t.status === "claimed")
                              ? "active"
                              : agentTasks.some((t) => t.role_tag === "arch" && t.status === "done")
                              ? "done"
                              : "idle",
                            "Задачи архитектуры и общий брифинг (project_brief_get)",
                          ],
                          [
                            "2. Код в Worktree",
                            agentTasks.some((t) => t.status === "claimed")
                              ? "active"
                              : agentTasks.some((t) => t.status === "review" || t.status === "done")
                              ? "done"
                              : "idle",
                            `В работе: ${agentTasks.filter((t) => t.status === "claimed").length}`,
                          ],
                          [
                            "3. Ревью / Проверка",
                            agentTasks.some((t) => t.status === "review")
                              ? "active"
                              : agentTasks.some((t) => t.status === "done")
                              ? "done"
                              : "idle",
                            `Ожидает ревью: ${agentTasks.filter((t) => t.status === "review").length}`,
                          ],
                          [
                            "4. Merge в main",
                            worktrees.some((w) => !w.is_main && w.ahead_commits > 0)
                              ? "active"
                              : "done",
                            `Готовых веток: ${worktrees.filter((w) => !w.is_main && w.ahead_commits > 0).length}`,
                          ],
                        ] as [string, string, string][]
                      ).map(([title, st, sub]) => (
                        <div key={title} className={`pipeline-node ${st}`}>
                          <strong>{title}</strong>
                          <span className="card-path">{sub}</span>
                        </div>
                      ))}
                    </div>
                  </div>

                  <div className="panel-box">
                    <h3>Живая лента событий команды (SQLite MCP)</h3>
                    <div className="log-list">
                      {teamEvents.length === 0 ? (
                        <div>Событий пока нет.</div>
                      ) : (
                        teamEvents.map((ev) => (
                          <div key={ev.id} className="search-hit">
                            <div className="card-head">
                              <span>
                                <strong>{ev.actor}</strong> · <code>{ev.action}</code>:{" "}
                                {ev.details}
                              </span>
                              <span className="card-path">
                                {formatRelativeTime(ev.created_at)}
                              </span>
                            </div>
                          </div>
                        ))
                      )}
                    </div>
                  </div>
                </>
              )}
            </>
          )}

          {/* 5. MEMORY & HANDOFF SECTION */}
          {v3Section === "memory" && (
            <>
              <div className="v3-section-head">
                <div>
                  <h2>Память и Эстафета</h2>
                  <p className="v3-section-sub">
                    Общая база знаний <code>antipod-memory</code> (SQLite FTS5) и
                    перенос веток между аккаунтами
                  </p>
                </div>
                <div className="toolbar">
                  <button
                    type="button"
                    className={memoryTab === "search" ? "btn-primary" : ""}
                    onClick={() => setMemoryTab("search")}
                  >
                    Поиск по чатам
                  </button>
                  <button
                    type="button"
                    className={memoryTab === "cards" ? "btn-primary" : ""}
                    onClick={() => setMemoryTab("cards")}
                  >
                    Карточки памяти ({memoryCards.length})
                  </button>
                </div>
              </div>

              {memoryTab === "search" && (
                <div className="panel-box">
                  <form className="form-row" onSubmit={handleSearchChats}>
                    <input
                      type="text"
                      value={chatQuery}
                      onChange={(e) => setChatQuery(e.target.value)}
                      placeholder="Поиск по артефактам и задачам всех профилей (SQLite FTS5)..."
                    />
                    <button type="submit" className="btn-primary">
                      Искать
                    </button>
                    <button
                      type="button"
                      onClick={handleReindexChats}
                      disabled={busy}
                    >
                      Обновить индекс
                    </button>
                  </form>
                  <div className="log-list">
                    {chatHits.length === 0 ? (
                      <div>
                        Ничего не найдено. Нажмите «Обновить индекс» для
                        сканирования всех профилей.
                      </div>
                    ) : (
                      chatHits.map((hit, idx) => {
                        const prof = profiles.find(
                          (p) => p.name === hit.profile_name
                        );
                        return (
                          <div key={idx} className="search-hit">
                            <div>
                              <strong>[{hit.profile_name}]</strong> {hit.title}
                            </div>
                            <div className="card-path">{hit.snippet}</div>
                            <div className="card-actions" style={{ marginTop: 4 }}>
                              {prof && prof.pid !== null ? (
                                <button
                                  type="button"
                                  onClick={() => handleFocus(hit.profile_name)}
                                >
                                  Фокус на {hit.profile_name}
                                </button>
                              ) : (
                                <button
                                  type="button"
                                  onClick={() => handleLaunch(hit.profile_name)}
                                >
                                  Запустить {hit.profile_name}
                                </button>
                              )}
                              <button
                                type="button"
                                className="btn-ghost"
                                onClick={() => handleOpenHandoff(hit.profile_name)}
                              >
                                Эстафета
                              </button>
                            </div>
                          </div>
                        );
                      })
                    )}
                  </div>
                </div>
              )}

              {memoryTab === "cards" && (
                <div className="panel-box">
                  <form onSubmit={handleSaveMemoryCard}>
                    <div className="form-row">
                      <input
                        type="text"
                        value={memTitle}
                        onChange={(e) => setMemTitle(e.target.value)}
                        placeholder="Заголовок правила/решения"
                        required
                      />
                      <input
                        type="text"
                        value={memScope}
                        onChange={(e) => setMemScope(e.target.value)}
                        placeholder="Область (global или имя проекта)"
                      />
                      <input
                        type="text"
                        value={memTags}
                        onChange={(e) => setMemTags(e.target.value)}
                        placeholder="Теги (через запятую)"
                      />
                    </div>
                    <div className="form-row" style={{ marginTop: 8 }}>
                      <input
                        type="text"
                        value={memContent}
                        onChange={(e) => setMemContent(e.target.value)}
                        placeholder="Суть решения или правила для всех аккаунтов..."
                        required
                      />
                      <button type="submit" className="btn-primary">
                        Добавить карточку
                      </button>
                    </div>
                  </form>
                  <div className="log-list">
                    {memoryCards.length === 0 ? (
                      <div>Карточек памяти пока нет.</div>
                    ) : (
                      memoryCards.map((card) => (
                        <div key={card.id} className="search-hit">
                          <div>
                            <strong>
                              #{card.id} [{card.scope}] {card.title}
                            </strong>{" "}
                            <span className="card-path">
                              (источник: {card.source_profile})
                            </span>
                          </div>
                          <div>{card.content}</div>
                          <div className="card-actions" style={{ marginTop: 4 }}>
                            <button
                              type="button"
                              className="btn-ghost"
                              onClick={() => handleDeleteMemoryCard(card.id)}
                            >
                              Удалить
                            </button>
                          </div>
                        </div>
                      ))
                    )}
                  </div>
                </div>
              )}
            </>
          )}

          {/* 5. ANTIPOD STORE (STAGE 3) */}
          {v3Section === "store" && (() => {
            const q = storeSearch.trim().toLowerCase();
            const filteredStore = storeItems.filter((item) => {
              if (storeFilter === "skill" && item.kind !== "skill") return false;
              if (storeFilter === "mcp" && item.kind !== "mcp") return false;
              if (storeFilter === "user" && item.source !== "user") return false;
              if (
                storeFilter === "installed" &&
                item.installed_in.length === 0
              ) {
                return false;
              }
              if (!q) return true;
              return (
                item.name.toLowerCase().includes(q) ||
                item.summary.toLowerCase().includes(q) ||
                item.description.toLowerCase().includes(q) ||
                item.permissions.some((pm) => pm.toLowerCase().includes(q))
              );
            });
            return (
              <>
                <div className="v3-section-head">
                  <div>
                    <h2>AntiPod Store</h2>
                    <p className="v3-section-sub">
                      Каталог скиллов (<code>SKILL.md</code>) и MCP-серверов с
                      правами доступа, локальным кэшем и установкой по профилям и
                      тегам
                    </p>
                  </div>
                  <button
                    type="button"
                    className="btn-primary"
                    onClick={() => setShowNewSkillModal(true)}
                  >
                    + Сохранить как скилл
                  </button>
                </div>

                <div className="store-toolbar">
                  <div className="store-pills">
                    {(
                      [
                        ["all", `Все (${storeItems.length})`],
                        [
                          "skill",
                          `Скиллы (${storeItems.filter((i) => i.kind === "skill").length})`,
                        ],
                        [
                          "mcp",
                          `MCP (${storeItems.filter((i) => i.kind === "mcp").length})`,
                        ],
                        [
                          "user",
                          `Мои скиллы (${storeItems.filter((i) => i.source === "user").length})`,
                        ],
                        [
                          "installed",
                          `Установленные (${storeItems.filter((i) => i.installed_in.length > 0).length})`,
                        ],
                      ] as [StoreFilter, string][]
                    ).map(([key, label]) => (
                      <button
                        key={key}
                        type="button"
                        className={`store-pill ${storeFilter === key ? "active" : ""}`}
                        onClick={() => setStoreFilter(key)}
                      >
                        {label}
                      </button>
                    ))}
                  </div>
                  <input
                    type="text"
                    className="store-search"
                    value={storeSearch}
                    onChange={(e) => setStoreSearch(e.target.value)}
                    placeholder="Поиск по скиллам, MCP, правам..."
                  />
                </div>

                {filteredStore.length === 0 ? (
                  <div className="empty">
                    <p>По выбранному фильтру ничего не найдено.</p>
                  </div>
                ) : (
                  <section className="grid">
                    {filteredStore.map((item) => (
                      <div
                        className="card store-card"
                        key={item.id}
                        onClick={() => handleOpenStoreItem(item)}
                      >
                        <div className="card-head">
                          <div className="card-title">
                            <span
                              className="engine-badge"
                              title={
                                item.kind === "skill"
                                  ? "Инструкция SKILL.md"
                                  : "MCP-сервер"
                              }
                            >
                              {item.kind === "skill" ? "SKILL" : "MCP"}
                            </span>
                            <strong>{item.name}</strong>
                          </div>
                          {item.installed_in.length > 0 ? (
                            <span className="pill running">
                              Уст.: {item.installed_in.length}
                            </span>
                          ) : (
                            <span className="pill stopped">Доступно</span>
                          )}
                        </div>
                        <div className="card-meta">
                          <div className="card-sub">{item.summary}</div>
                          <div className="store-perms">
                            {item.permissions.map((perm) => (
                              <span
                                key={perm}
                                className={`perm-chip ${
                                  perm === "Терминал" || perm === "API-ключ"
                                    ? "warn"
                                    : ""
                                }`}
                              >
                                {perm}
                              </span>
                            ))}
                            {item.source === "user" && (
                              <span className="perm-chip">Мой скилл</span>
                            )}
                          </div>
                          <div className="store-meta-row">
                            <span>~{item.token_estimate} токенов</span>
                            <span>
                              v{item.version} ·{" "}
                              {item.cached ? "Кэш ✓" : item.source}
                            </span>
                          </div>
                        </div>
                      </div>
                    ))}
                  </section>
                )}
              </>
            );
          })()}

          {/* 6. ACTIVITY & LOGS SECTION */}
          {v3Section === "activity" && (
            <>
              <div className="v3-section-head">
                <div>
                  <h2>Активность и журнал событий</h2>
                  <p className="v3-section-sub">
                    Активно окон: {runningCount} · ОЗУ: {totalRamMb} MB · Шагов за
                    5 часов: {total5hTurns}
                  </p>
                </div>
                <button
                  type="button"
                  className="btn-ghost"
                  onClick={handleClearLogs}
                >
                  Очистить журнал
                </button>
              </div>
              <div className="panel-box">
                <div className="log-list">
                  {logs.length === 0 ? (
                    <div>Событий пока нет.</div>
                  ) : (
                    logs.map((line, idx) => <div key={idx}>{line}</div>)
                  )}
                </div>
              </div>
            </>
          )}

          {/* 7. SETTINGS SECTION */}
          {v3Section === "settings" && (
            <>
              <div className="v3-section-head">
                <div>
                  <h2>Настройки AntiPod v3</h2>
                  <p className="v3-section-sub">
                    Локализация IDE, MCP-память, Антидетект API, обновления и бэкап
                  </p>
                </div>
              </div>

              <div className="panel-box">
                <h3>Локализация Antigravity IDE и MCP-память</h3>
                <div className="form-row">
                  <label className="toggle">
                    <input
                      type="checkbox"
                      checked={enableMcpMemory}
                      onChange={(e) => setEnableMcpMemory(e.target.checked)}
                    />
                    <span>
                      Встроенный MCP <code>antipod-memory</code> во всех профилях
                    </span>
                  </label>
                </div>
                <div className="form-row">
                  <input
                    type="password"
                    value={geminiApiKey}
                    onChange={(e) => setGeminiApiKey(e.target.value)}
                    placeholder="Gemini API Key (опц.) — для сжатия «Эстафеты»"
                  />
                  <button
                    type="button"
                    className="btn-primary"
                    onClick={() => handleSaveAssistantSettings(false)}
                    disabled={busy}
                  >
                    Сохранить настройки
                  </button>
                </div>
                <div className="form-row">
                  <span className="card-sub">
                    Патч русификации Antigravity IDE:{" "}
                    <strong>
                      {!ruPatchStatus?.supported
                        ? "Antigravity IDE не найден"
                        : ruPatchStatus.patched
                        ? "Применён"
                        : "Не применён"}
                    </strong>
                  </span>
                  <button
                    type="button"
                    className="btn-primary"
                    onClick={() => {
                      setEnableRuPatch(true);
                      void handleSaveAssistantSettings(true, true);
                    }}
                    disabled={busy || !ruPatchStatus?.supported}
                  >
                    Применить патч RU
                  </button>
                  <button
                    type="button"
                    onClick={() => {
                      setEnableRuPatch(false);
                      void handleSaveAssistantSettings(true, false);
                    }}
                    disabled={busy || !ruPatchStatus?.patched}
                  >
                    Откатить патч
                  </button>
                </div>
              </div>

              <div className="panel-box">
                <h3>Антидетект-браузер (Local API)</h3>
                <div className="form-row">
                  <select
                    value={provider}
                    onChange={(e) =>
                      handleProviderChange(e.target.value as AntidetectProvider)
                    }
                  >
                    {ANTIDETECT_PROVIDERS.map((item) => (
                      <option key={item.id} value={item.id}>
                        {item.label}
                      </option>
                    ))}
                  </select>
                  <input
                    type="text"
                    value={mlApiUrl}
                    onChange={(e) => setMlApiUrl(e.target.value)}
                    placeholder={providerMeta(provider).defaultUrl}
                  />
                  <input
                    type="password"
                    value={mlApiToken}
                    onChange={(e) => setMlApiToken(e.target.value)}
                    placeholder="API-токен (если требуется)"
                  />
                  <button
                    type="button"
                    onClick={handleSaveMostLogin}
                    disabled={mlLoading}
                  >
                    Сохранить API
                  </button>
                  <button
                    type="button"
                    className="btn-primary"
                    onClick={handleLoadMostLoginProfiles}
                    disabled={mlLoading}
                  >
                    {mlLoading ? "Загрузка..." : "Загрузить профили"}
                  </button>
                </div>
              </div>

              <div className="panel-box">
                <h3>Система, миграция и обновления</h3>
                <div className="form-row">
                  <label className="toggle">
                    <input
                      type="checkbox"
                      checked={interceptOauth}
                      onChange={handleToggleInterceptOauth}
                    />
                    <span>Перехват OAuth</span>
                  </label>
                  <label className="toggle">
                    <input
                      type="checkbox"
                      checked={autostart}
                      onChange={handleToggleAutostart}
                    />
                    <span>Автозапуск с Windows</span>
                  </label>
                  <label className="toggle">
                    <input
                      type="checkbox"
                      checked={watchMode}
                      onChange={handleToggleWatchMode}
                    />
                    <span>Мониторинг прокси и сбоев</span>
                  </label>
                </div>
                <div className="toolbar">
                  <button
                    type="button"
                    onClick={handlePrepareAntigravityUpdate}
                    disabled={busy}
                  >
                    Обновить Antigravity (1 клик)
                  </button>
                  <button
                    type="button"
                    onClick={() => setShowSystemImport(true)}
                    disabled={busy}
                  >
                    Импорт из системы
                  </button>
                  <button
                    type="button"
                    onClick={handleExportBackup}
                    disabled={busy}
                  >
                    Бэкап (профили + память)
                  </button>
                  <button
                    type="button"
                    onClick={handleExportConfig}
                    disabled={busy}
                  >
                    Экспорт конфига
                  </button>
                  <button
                    type="button"
                    onClick={handleImportConfig}
                    disabled={busy}
                  >
                    Импорт конфига
                  </button>
                  <button
                    type="button"
                    onClick={handleCheckUpdates}
                    disabled={checkingUpdate}
                  >
                    {checkingUpdate ? "Проверка..." : "Обновления AntiPod"}
                  </button>
                </div>
              </div>

              <div className="panel-box">
                <h3>Снимки и откат конфигов (Snapshots)</h3>
                <p className="modal-desc" style={{ marginBottom: 10 }}>
                  AntiPod автоматически сохраняет снимок <code>profiles.toml</code>{" "}
                  и MCP-конфигов профилей перед установкой или удалением из Store.
                </p>
                <div className="form-row">
                  <input
                    type="text"
                    value={snapReason}
                    onChange={(e) => setSnapReason(e.target.value)}
                    placeholder="Комментарий к снимку (необязательно)"
                  />
                  <button
                    type="button"
                    className="btn-primary"
                    onClick={() => void handleCreateSnapshot()}
                    disabled={busy}
                  >
                    Создать снимок сейчас
                  </button>
                </div>
                <div className="log-list" style={{ marginTop: 10 }}>
                  {snapshots.length === 0 ? (
                    <div>Сохранённых снимков пока нет.</div>
                  ) : (
                    snapshots.map((snap) => (
                      <div key={snap.id} className="search-hit">
                        <div className="card-head">
                          <div>
                            <strong>{snap.reason}</strong>{" "}
                            <span className="card-path">
                              ({snap.scope} · файлов: {snap.files_count})
                            </span>
                          </div>
                          <span className="card-path">
                            {formatRelativeTime(snap.created_at)}
                          </span>
                        </div>
                        <div className="card-actions" style={{ marginTop: 4 }}>
                          <button
                            type="button"
                            className="btn-primary"
                            onClick={() => void handleRestoreSnapshot(snap.id)}
                            disabled={busy}
                          >
                            Откатить конфиги
                          </button>
                          <button
                            type="button"
                            className="btn-ghost"
                            onClick={() => void handleDeleteSnapshot(snap.id)}
                            disabled={busy}
                          >
                            Удалить
                          </button>
                        </div>
                      </div>
                    ))
                  )}
                </div>
              </div>
            </>
          )}
        </main>
      </div>

      {/* PROFILE ADD/EDIT MODAL */}
      {showProfileModal && (
        <div
          className="modal-backdrop"
          onClick={() => setShowProfileModal(false)}
        >
          <form
            className="modal-card"
            style={{ maxWidth: 720 }}
            onClick={(e) => e.stopPropagation()}
            onSubmit={handleAddProfile}
          >
            <div className="modal-head">
              <h2>
                {editingOriginalName
                  ? `Редактирование профиля "${editingOriginalName}"`
                  : "Добавить профиль"}
              </h2>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setShowProfileModal(false)}
                title="Закрыть"
              >
                ×
              </button>
            </div>
            <div className="form-row">
              <input
                type="text"
                placeholder="Имя (например, client-1)"
                value={newName}
                onChange={(e) => setNewName(e.target.value)}
                required
              />
              <select
                value={newEngine}
                onChange={(e) => setNewEngine(e.target.value as EngineKind)}
                title="Исполнитель / AI-движок"
              >
                <option value="antigravity">Antigravity (AG)</option>
                <option value="opencode">OpenCode (OC)</option>
                <option value="claude_code">Claude Code (CC)</option>
                <option value="cursor">Cursor (CR)</option>
                <option value="codex">Codex (CX)</option>
                <option value="custom_cli">Свой CLI</option>
              </select>
              {newEngine === "antigravity" && (
                <select
                  value={newMode}
                  onChange={(e) => setNewMode(e.target.value as LaunchMode)}
                >
                  <option value="ide">IDE</option>
                  <option value="app">Standalone App</option>
                </select>
              )}
              <input
                type="color"
                value={newColor}
                onChange={(e) => setNewColor(e.target.value)}
                title="Цвет заголовка окна"
              />
            </div>
            {newEngine !== "antigravity" ? (
              <>
                <div className="form-row" style={{ marginTop: 8 }}>
                  <input
                    type="text"
                    value={newCustomCommand}
                    onChange={(e) => setNewCustomCommand(e.target.value)}
                    placeholder={`Команда запуска (опц., по умолчанию для ${engineLabel(newEngine)})`}
                  />
                </div>
                <div className="form-row" style={{ marginTop: 8 }}>
                  <textarea
                    value={newExtraEnv}
                    onChange={(e) => setNewExtraEnv(e.target.value)}
                    placeholder={
                      "Переменные окружения / API-ключи (по одной на строку, напр.:\nOPENROUTER_API_KEY=sk-...\nANTHROPIC_API_KEY=sk-...)"
                    }
                    rows={3}
                    style={{
                      width: "100%",
                      background: "var(--bg)",
                      color: "var(--text)",
                      border: "1px solid var(--border)",
                      borderRadius: 7,
                      padding: 8,
                      fontFamily: "Consolas, monospace",
                      fontSize: 12,
                    }}
                  />
                </div>
              </>
            ) : (
              <div className="form-row" style={{ marginTop: 8 }}>
                <input
                  type="text"
                  value={newChromeProfile}
                  onChange={(e) => setNewChromeProfile(e.target.value)}
                  placeholder="Профиль Chrome (опц.)"
                />
              </div>
            )}
            <div className="form-row" style={{ marginTop: 8 }}>
              <select
                value={newProfileProvider}
                onChange={(e) =>
                  setNewProfileProvider(
                    e.target.value as "" | AntidetectProvider
                  )
                }
              >
                <option value="">
                  Антидетект: По умолчанию ({providerMeta(provider).label})
                </option>
                {ANTIDETECT_PROVIDERS.map((item) => (
                  <option key={item.id} value={item.id}>
                    {item.label}
                  </option>
                ))}
              </select>
              <input
                type="text"
                value={newMostLoginId}
                onChange={(e) => setNewMostLoginId(e.target.value)}
                placeholder={`${providerMeta(newProfileProvider || provider).label} profileId (опц.)`}
              />
              {mlProfiles.length > 0 && (
                <select
                  value={newMostLoginId}
                  onChange={(e) => setNewMostLoginId(e.target.value)}
                >
                  <option value="">
                    -- Выбрать из {providerMeta(provider).label} --
                  </option>
                  {mlProfiles.map((m) => (
                    <option key={m.id} value={m.id}>
                      {m.name} ({m.id.slice(0, 8)}...)
                    </option>
                  ))}
                </select>
              )}
            </div>
            <div className="form-row" style={{ marginTop: 8 }}>
              <input
                type="text"
                value={newBrowserPath}
                onChange={(e) => setNewBrowserPath(e.target.value)}
                placeholder="Браузер по умолчанию (опц.): путь к .exe"
              />
              <button type="button" onClick={handlePickBrowser}>
                Выбрать .exe
              </button>
            </div>
            <div className="form-row" style={{ marginTop: 8 }}>
              <button
                type="button"
                className={newProxyMode === "pool" ? "btn-primary" : ""}
                onClick={() => setNewProxyMode("pool")}
              >
                Выбрать из пула ({proxyPool.length})
              </button>
              <button
                type="button"
                className={newProxyMode === "manual" ? "btn-primary" : ""}
                onClick={() => setNewProxyMode("manual")}
              >
                Ввести вручную
              </button>
            </div>
            {newProxyMode === "pool" ? (
              <div className="form-row" style={{ marginTop: 8 }}>
                <select
                  value={newProxyId}
                  onChange={(e) => setNewProxyId(e.target.value)}
                >
                  <option value="">-- Без прокси из пула --</option>
                  {proxyPool.map((px) => (
                    <option key={px.id} value={px.id}>
                      {px.name} ({px.masked})
                    </option>
                  ))}
                </select>
                <button
                  type="button"
                  onClick={() => {
                    const sel = proxyPool.find((x) => x.id === newProxyId);
                    if (sel) {
                      void handleTestProxy(sel.url, "form", sel.name);
                    }
                  }}
                  disabled={!newProxyId || testingKey !== null}
                >
                  {testingKey === "form" ? "Проверка..." : "Тест прокси"}
                </button>
              </div>
            ) : (
              <div className="form-row" style={{ marginTop: 8 }}>
                <input
                  type="text"
                  value={newProxy}
                  onChange={(e) => setNewProxy(e.target.value)}
                  placeholder="http://user:pass@ip:port, socks5://user:pass@ip:port или ip:port:user:pass"
                />
                <button
                  type="button"
                  onClick={() =>
                    handleTestProxy(newProxy, "form", newName.trim() || "форма")
                  }
                  disabled={!newProxy.trim() || testingKey !== null}
                >
                  {testingKey === "form" ? "Проверка..." : "Тест прокси"}
                </button>
              </div>
            )}
            <div className="form-row" style={{ marginTop: 8 }}>
              <input
                type="text"
                value={newTags}
                onChange={(e) => setNewTags(e.target.value)}
                placeholder="Теги через запятую (напр.: YouTube, Работа)"
              />
            </div>
            <div className="form-row" style={{ marginTop: 8 }}>
              <input
                type="text"
                value={newProject}
                onChange={(e) => setNewProject(e.target.value)}
                placeholder="Путь к папке проекта"
              />
              <button type="button" onClick={handlePickFolder}>
                Выбрать папку
              </button>
              <button type="submit" className="btn-primary" disabled={busy}>
                {editingOriginalName ? "Обновить" : "Сохранить"}
              </button>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => {
                  setEditingOriginalName(null);
                  setShowProfileModal(false);
                }}
                disabled={busy}
              >
                Отмена
              </button>
            </div>
          </form>
        </div>
      )}

      {/* COMMAND PALETTE (Ctrl+K) */}
      {showCmdPalette && (
        <div
          className="modal-backdrop"
          onClick={() => setShowCmdPalette(false)}
        >
          <div
            className="modal-card cmd-card"
            onClick={(e) => e.stopPropagation()}
          >
            <input
              type="text"
              autoFocus
              value={cmdQuery}
              onChange={(e) => setCmdQuery(e.target.value)}
              placeholder="Введите имя профиля, проекта, прокси или раздела (Esc — закрыть)..."
              style={{ width: "100%" }}
            />
            <div className="cmd-list">
              {profiles
                .filter((p) =>
                  !cmdQuery.trim()
                    ? true
                    : p.name
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase()) ||
                      p.default_project
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase())
                )
                .map((p) => (
                  <button
                    key={`cmd-p-${p.name}`}
                    type="button"
                    className="cmd-item"
                    onClick={() => {
                      setShowCmdPalette(false);
                      if (p.pid !== null) {
                        void handleFocus(p.name);
                      } else {
                        void handleLaunch(p.name);
                      }
                    }}
                  >
                    <span>
                      <strong>{p.name}</strong> ·{" "}
                      <span className="cmd-item-sub">{p.default_project}</span>
                    </span>
                    <span className={p.pid !== null ? "pill running" : "pill stopped"}>
                      {p.pid !== null ? "Фокус" : "Запустить"}
                    </span>
                  </button>
                ))}
              {(
                [
                  ["workspaces", "Перейти: Проекты (Workspaces)"],
                  ["engines", "Перейти: Исполнители"],
                  ["proxies", "Перейти: Пул прокси"],
                  ["team", "Перейти: Команда (задачи и Git Worktree)"],
                  ["memory", "Перейти: Память и поиск"],
                  ["store", "Перейти: AntiPod Store (скиллы и MCP)"],
                  ["settings", "Перейти: Настройки и снимки"],
                ] as [V3Section, string][]
              )
                .filter(([, label]) =>
                  !cmdQuery.trim()
                    ? true
                    : label.toLowerCase().includes(cmdQuery.trim().toLowerCase())
                )
                .map(([sec, label]) => (
                  <button
                    key={`cmd-s-${sec}`}
                    type="button"
                    className="cmd-item"
                    onClick={() => {
                      setShowCmdPalette(false);
                      handleSelectSection(sec);
                    }}
                  >
                    <span>{label}</span>
                    <span className="cmd-item-sub">Раздел</span>
                  </button>
                ))}
              {cmdQuery.trim() &&
                combinedWorkspaces
                  .filter(
                    (ws) =>
                      ws.name
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase()) ||
                      ws.path
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase())
                  )
                  .slice(0, 5)
                  .map((ws) => (
                    <button
                      key={`cmd-ws-${ws.path}`}
                      type="button"
                      className="cmd-item"
                      onClick={() => {
                        setShowCmdPalette(false);
                        handleSelectSection("workspaces");
                      }}
                    >
                      <span>
                        <strong>{ws.name}</strong> ·{" "}
                        <span className="cmd-item-sub">{ws.path}</span>
                      </span>
                      <span className="cmd-item-sub">Проект</span>
                    </button>
                  ))}
              {cmdQuery.trim() &&
                memoryCards
                  .filter(
                    (mc) =>
                      mc.title
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase()) ||
                      mc.content
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase())
                  )
                  .slice(0, 5)
                  .map((mc) => (
                    <button
                      key={`cmd-mc-${mc.id}`}
                      type="button"
                      className="cmd-item"
                      onClick={() => {
                        setShowCmdPalette(false);
                        handleSelectSection("memory");
                        setMemoryTab("cards");
                      }}
                    >
                      <span>
                        <strong>
                          #{mc.id} [{mc.scope}] {mc.title}
                        </strong>{" "}
                        ·{" "}
                        <span className="cmd-item-sub">
                          {mc.content.slice(0, 60)}
                        </span>
                      </span>
                      <span className="cmd-item-sub">Память</span>
                    </button>
                  ))}
              {cmdQuery.trim() &&
                agentTasks
                  .filter(
                    (tk) =>
                      tk.title
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase()) ||
                      tk.description
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase())
                  )
                  .slice(0, 5)
                  .map((tk) => (
                    <button
                      key={`cmd-tk-${tk.id}`}
                      type="button"
                      className="cmd-item"
                      onClick={() => {
                        setShowCmdPalette(false);
                        handleSelectSection("team");
                      }}
                    >
                      <span>
                        <strong>
                          #{tk.id} {tk.title}
                        </strong>{" "}
                        · <span className="cmd-item-sub">{tk.status}</span>
                      </span>
                      <span className="cmd-item-sub">Команда</span>
                    </button>
                  ))}
              {cmdQuery.trim() &&
                storeItems
                  .filter(
                    (it) =>
                      it.name
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase()) ||
                      it.summary
                        .toLowerCase()
                        .includes(cmdQuery.trim().toLowerCase())
                  )
                  .slice(0, 6)
                  .map((it) => (
                    <button
                      key={`cmd-st-${it.id}`}
                      type="button"
                      className="cmd-item"
                      onClick={() => {
                        setShowCmdPalette(false);
                        handleSelectSection("store");
                        handleOpenStoreItem(it);
                      }}
                    >
                      <span>
                        <strong>{it.name}</strong> ·{" "}
                        <span className="cmd-item-sub">{it.summary}</span>
                      </span>
                      <span className="cmd-item-sub">
                        Store ({it.kind.toUpperCase()})
                      </span>
                    </button>
                  ))}
            </div>
          </div>
        </div>
      )}

      {handoffData && (
        <div
          className="modal-backdrop"
          onClick={() => setHandoffData(null)}
        >
          <div
            className="modal-card"
            style={{ maxWidth: 680 }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="modal-head">
              <h2>Эстафета и смена аккаунта ({handoffData.profile_name})</h2>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setHandoffData(null)}
                title="Закрыть"
              >
                ×
              </button>
            </div>
            <p className="modal-desc">
              Сообщений: {handoffData.transcript_messages} · артефактов:{" "}
              {handoffData.source_files} · карточек памяти:{" "}
              {handoffData.memory_cards_used}.
            </p>
            <div className="card-actions" style={{ marginBottom: 8 }}>
              <button
                type="button"
                className={handoffFormat === "native" ? "btn-primary" : ""}
                onClick={() => void handleSwitchHandoffFormat("native")}
                title="Подробный конспект для Antigravity"
              >
                Для Antigravity
              </button>
              <button
                type="button"
                className={handoffFormat === "neutral" ? "btn-primary" : ""}
                onClick={() => void handleSwitchHandoffFormat("neutral")}
                title="Нейтральный Markdown-слепок (Цель / Файлы / Сделано / Следующий шаг) для OpenCode, Claude Code, Cursor и Codex"
              >
                Нейтральный (OpenCode / Claude / Cursor / Codex)
              </button>
            </div>
            {handoffConversations.length > 0 && (
              <div className="form-row" style={{ marginBottom: 8 }}>
                <select
                  value={handoffData.conversation_id ?? ""}
                  onChange={(e) =>
                    handleSelectHandoffConversation(e.target.value)
                  }
                  style={{ width: "100%" }}
                >
                  {handoffConversations.map((c) => (
                    <option key={c.conversation_id} value={c.conversation_id}>
                      {c.title}
                      {c.artifact_count > 0 ? ` (${c.artifact_count} md)` : ""}
                      {c.has_transcript ? " [диалог]" : ""}
                    </option>
                  ))}
                </select>
              </div>
            )}
            <textarea
              className="handoff-textarea"
              value={handoffData.prompt}
              onChange={(e) =>
                setHandoffData({ ...handoffData, prompt: e.target.value })
              }
            />
            <div className="form-row" style={{ marginTop: 10 }}>
              <select
                value={handoffTargetProfile}
                onChange={(e) => setHandoffTargetProfile(e.target.value)}
              >
                <option value="">-- Просто скопировать в буфер --</option>
                {profiles
                  .filter((p) => p.name !== handoffData.profile_name)
                  .map((p) => (
                    <option key={p.name} value={p.name}>
                      Продолжить на: {p.name} [{engineBadge(p.engine ?? "antigravity")}] (
                      {p.pid !== null ? "запущен" : "запустить"})
                    </option>
                  ))}
              </select>
              {geminiApiKey.trim() && (
                <button
                  type="button"
                  onClick={handleCompressHandoffWithGemini}
                  disabled={handoffCompressing}
                >
                  {handoffCompressing ? "Сжатие..." : "Сжать через Gemini"}
                </button>
              )}
            </div>
            {handoffTargetProfile && (
              <div className="form-row" style={{ marginTop: 8 }}>
                <label className="toggle">
                  <input
                    type="checkbox"
                    checked={handoffCopyBranch}
                    onChange={(e) => setHandoffCopyBranch(e.target.checked)}
                  />
                  <span>Перенести файлы ветки</span>
                </label>
                <label className="toggle">
                  <input
                    type="checkbox"
                    checked={handoffCloseSource}
                    onChange={(e) => setHandoffCloseSource(e.target.checked)}
                  />
                  <span>Закрыть старый профиль</span>
                </label>
                <label
                  className="toggle"
                  title="НЕ подключается автоматически — только если отметить вручную для git push"
                >
                  <input
                    type="checkbox"
                    checked={handoffLinkSsh}
                    onChange={(e) => setHandoffLinkSsh(e.target.checked)}
                  />
                  <span>Подключить SSH-ключ</span>
                </label>
              </div>
            )}
            <div className="modal-actions" style={{ marginTop: 10 }}>
              <button
                type="button"
                onClick={handleCopyConversationFiles}
                disabled={
                  !handoffTargetProfile || !handoffData.conversation_id
                }
                title="Скопировать только файлы ветки (brain + название) без переключения"
              >
                Перенести ветку
              </button>
              <button
                type="button"
                onClick={handleCopyHandoffAndSwitch}
              >
                Копировать и перейти
              </button>
              {handoffTargetProfile && (
                <button
                  type="button"
                  className="btn-primary"
                  onClick={handleQuickSwitchAccount}
                  disabled={busy}
                  title="В 1 клик: скопировать конспект + перенести ветку + переключиться на новый профиль"
                >
                  Сменить аккаунт (1 клик)
                </button>
              )}
            </div>
          </div>
        </div>
      )}

      {showSystemImport && (
        <div
          className="modal-backdrop"
          onClick={() => setShowSystemImport(false)}
        >
          <form
            className="modal-card"
            onClick={(e) => e.stopPropagation()}
            onSubmit={handleSystemImport}
          >
            <div className="modal-head">
              <h2>Импорт системного аккаунта</h2>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setShowSystemImport(false)}
                title="Закрыть"
              >
                ×
              </button>
            </div>
            <p className="modal-desc">
              Скопирует сессию, настройки, историю диалогов и расширения из
              обычного Antigravity (<code>%APPDATA%\Antigravity</code> и{" "}
              <code>~/.gemini</code>) в профиль AntiPod без тяжёлого кэша.
              Перед импортом закройте обычный Antigravity.
            </p>
            <div className="form-row" style={{ marginBottom: 14 }}>
              <input
                type="text"
                value={sysImportName}
                onChange={(e) => setSysImportName(e.target.value)}
                placeholder="Имя профиля (например, main)"
                required
              />
              <select
                value={sysImportMode}
                onChange={(e) => setSysImportMode(e.target.value as LaunchMode)}
              >
                <option value="ide">IDE</option>
                <option value="app">Standalone App</option>
              </select>
            </div>
            <div className="modal-actions">
              <button
                type="button"
                onClick={() => setShowSystemImport(false)}
                disabled={busy}
              >
                Отмена
              </button>
              <button type="submit" className="btn-primary" disabled={busy}>
                {busy ? "Копирование..." : "Импортировать"}
              </button>
            </div>
          </form>
        </div>
      )}

      {/* ANTIPOD STORE SLIDE-OVER DRAWER */}
      {activeStoreItem && (
        <div
          className="v3-drawer-backdrop"
          onClick={() => setActiveStoreItem(null)}
        >
          <aside className="v3-drawer" onClick={(e) => e.stopPropagation()}>
            <div className="v3-drawer-head">
              <div>
                <div className="card-title">
                  <span className="engine-badge">
                    {activeStoreItem.kind === "skill" ? "SKILL" : "MCP"}
                  </span>
                  <h3>{activeStoreItem.name}</h3>
                </div>
                <div className="v3-section-sub">
                  v{activeStoreItem.version} · ~{activeStoreItem.token_estimate}{" "}
                  токенов ·{" "}
                  {activeStoreItem.source === "user"
                    ? "Пользовательский"
                    : "Встроенный каталог"}
                </div>
              </div>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setActiveStoreItem(null)}
                title="Закрыть панель"
              >
                ×
              </button>
            </div>

            <div className="store-perms">
              {activeStoreItem.permissions.map((perm) => (
                <span
                  key={perm}
                  className={`perm-chip ${
                    perm === "Терминал" || perm === "API-ключ" ? "warn" : ""
                  }`}
                >
                  Права: {perm}
                </span>
              ))}
              {activeStoreItem.cached && (
                <span className="perm-chip">Локальный кэш ✓</span>
              )}
            </div>

            <p className="modal-desc" style={{ marginBottom: 0 }}>
              {activeStoreItem.description}
            </p>

            {activeStoreItem.installed_in.length > 0 && (
              <div className="v3-drawer-section">
                <label>Сейчас установлено в профилях:</label>
                <div className="store-perms">
                  {activeStoreItem.installed_in.map((pn) => (
                    <span key={pn} className="pill running">
                      {pn}
                    </span>
                  ))}
                </div>
              </div>
            )}

            <div className="v3-drawer-section">
              <label>
                {activeStoreItem.kind === "skill"
                  ? "Предпросмотр SKILL.md"
                  : "Команда запуска MCP"}
              </label>
              <pre className="v3-drawer-pre">
                {activeStoreItem.kind === "skill"
                  ? activeStoreItem.skill_markdown ?? ""
                  : `${activeStoreItem.mcp_command ?? ""} ${(activeStoreItem.mcp_args ?? []).join(" ")}`}
              </pre>
            </div>

            {activeStoreItem.env_keys.length > 0 && (
              <div className="v3-drawer-section">
                <label>Переменные окружения / API-ключи (необязательно):</label>
                {activeStoreItem.env_keys.map((ek) => (
                  <input
                    key={ek}
                    type="password"
                    value={storeEnvInputs[ek] ?? ""}
                    onChange={(e) =>
                      setStoreEnvInputs((prev) => ({
                        ...prev,
                        [ek]: e.target.value,
                      }))
                    }
                    placeholder={ek}
                  />
                ))}
              </div>
            )}

            <div className="v3-drawer-section">
              <label>Куда установить / откуда удалить:</label>
              <select
                value={storeTarget}
                onChange={(e) => setStoreTarget(e.target.value)}
              >
                <option value="global">
                  Глобально (во все {profiles.length} профил.)
                </option>
                {allTags.map((tag) => (
                  <option key={`tag:${tag}`} value={`tag:${tag}`}>
                    По тегу: #{tag}
                  </option>
                ))}
                {profiles.map((p) => (
                  <option key={`profile:${p.name}`} value={`profile:${p.name}`}>
                    Профиль: {p.name} ({engineLabel(p.engine ?? "antigravity")})
                  </option>
                ))}
              </select>
            </div>

            <div className="modal-actions" style={{ marginTop: "auto" }}>
              {activeStoreItem.installed_in.length > 0 && (
                <button
                  type="button"
                  className="btn-danger"
                  onClick={() => void handleUninstallStoreItem()}
                  disabled={busy}
                >
                  Удалить из выбранного
                </button>
              )}
              <button
                type="button"
                className="btn-primary"
                onClick={() => void handleInstallStoreItem()}
                disabled={busy}
              >
                {busy ? "Применение..." : "Установить в 1 клик"}
              </button>
            </div>
          </aside>
        </div>
      )}

      {/* SAVE CUSTOM SKILL MODAL */}
      {showNewSkillModal && (
        <div
          className="modal-backdrop"
          onClick={() => setShowNewSkillModal(false)}
        >
          <form
            className="modal-card"
            style={{ maxWidth: 560 }}
            onClick={(e) => e.stopPropagation()}
            onSubmit={handleCreateCustomSkill}
          >
            <div className="modal-head">
              <h2>Сохранить как скилл (SKILL.md)</h2>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setShowNewSkillModal(false)}
              >
                ×
              </button>
            </div>
            <p className="modal-desc">
              Сохраните удачный промпт или регламент в AntiPod Store, чтобы
              устанавливать его в 1 клик в любые профили, проекты и движки.
            </p>
            <div className="form-grid" style={{ gap: 10 }}>
              <input
                type="text"
                required
                value={newSkillName}
                onChange={(e) => setNewSkillName(e.target.value)}
                placeholder="Название скилла (например: Strict TypeScript Audit)"
              />
              <input
                type="text"
                value={newSkillSummary}
                onChange={(e) => setNewSkillSummary(e.target.value)}
                placeholder="Краткое описание (1 строка)"
              />
              <div className="store-perms">
                {["Файлы", "Сеть", "Терминал", "API-ключ"].map((perm) => {
                  const checked = newSkillPerms.includes(perm);
                  return (
                    <label
                      key={perm}
                      className="toggle"
                      style={{ marginRight: 10 }}
                    >
                      <input
                        type="checkbox"
                        checked={checked}
                        onChange={(e) => {
                          if (e.target.checked) {
                            setNewSkillPerms((prev) =>
                              prev.includes(perm) ? prev : [...prev, perm]
                            );
                          } else {
                            setNewSkillPerms((prev) =>
                              prev.filter((x) => x !== perm)
                            );
                          }
                        }}
                      />
                      <span>{perm}</span>
                    </label>
                  );
                })}
              </div>
              <textarea
                className="handoff-textarea"
                style={{ minHeight: 180 }}
                required
                value={newSkillMarkdown}
                onChange={(e) => setNewSkillMarkdown(e.target.value)}
              />
            </div>
            <div className="modal-actions" style={{ marginTop: 12 }}>
              <button
                type="button"
                onClick={() => setShowNewSkillModal(false)}
                disabled={busy}
              >
                Отмена
              </button>
              <button type="submit" className="btn-primary" disabled={busy}>
                {busy ? "Сохранение..." : "Сохранить в Store"}
              </button>
            </div>
          </form>
        </div>
      )}

      {showAbout && (
        <div className="modal-backdrop" onClick={() => setShowAbout(false)}>
          <div className="modal-card" onClick={(e) => e.stopPropagation()}>
            <div className="modal-head">
              <h2>О программе AntiPod</h2>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setShowAbout(false)}
                title="Закрыть"
              >
                ×
              </button>
            </div>
            <p className="modal-desc">
              Нативный лаунчер и менеджер изолированных профилей Google
              Antigravity для Windows.
            </p>
            <div className="modal-info">
              <div>
                <strong>Версия:</strong> v{appVersion}
              </div>
              <div>
                <strong>Стек:</strong> Rust + Tauri v2 (Windows x64)
              </div>
              <div>
                <strong>Лицензия:</strong> Apache-2.0 (Open Source)
              </div>
              <div>
                <strong>Репозиторий:</strong>{" "}
                <code>github.com/pirotehnikng-cloud/antipod</code>
              </div>
              {updateInfo && (
                <div>
                  <strong>Обновления:</strong>{" "}
                  {updateInfo.hasUpdate
                    ? `Доступна новая версия v${updateInfo.latest}`
                    : `Актуальная версия (v${updateInfo.latest})`}
                </div>
              )}
            </div>
            <div className="modal-actions">
              {updateInfo?.hasUpdate && updateInfo.portableZipUrl && (
                <button
                  type="button"
                  className="btn-primary"
                  onClick={handleSelfUpdateAntipod}
                  disabled={selfUpdating}
                  title="Скачать новый AntiPod.exe, заменить текущий и перезапустить программу"
                >
                  {selfUpdating
                    ? "Обновление..."
                    : `Обновить AntiPod до v${updateInfo.latest} (1 клик)`}
                </button>
              )}
              <button
                type="button"
                onClick={handleCheckUpdates}
                disabled={checkingUpdate}
              >
                {checkingUpdate ? "Проверка..." : "Проверить обновления"}
              </button>
              <button
                type="button"
                className="btn-primary"
                onClick={() => {
                  void handleOpenReleases();
                }}
              >
                Открыть GitHub / Релизы
              </button>
              <button type="button" onClick={() => setShowAbout(false)}>
                Закрыть
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
