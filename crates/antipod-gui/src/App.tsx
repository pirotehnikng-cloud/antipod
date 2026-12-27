import { useEffect, useRef, useState, type FormEvent } from "react";
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";

type LaunchMode = "ide" | "app";
type UiLayout = "grid" | "sidebar" | "table";
type SidebarSection = "profiles" | "logs";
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

interface ProfileStatus {
  name: string;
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
  proxy_display: string | null;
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
  const [appVersion, setAppVersion] = useState("2.7.0");
  const [uiLayout, setUiLayout] = useState<UiLayout>(() => {
    const saved = localStorage.getItem("antipod_ui_layout");
    return saved === "sidebar" || saved === "table" ? saved : "grid";
  });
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
  const [showToolsMenu, setShowToolsMenu] = useState(false);
  const [showProfileModal, setShowProfileModal] = useState(false);
  const [showAntidetectModal, setShowAntidetectModal] = useState(false);
  const [sidebarSection, setSidebarSection] =
    useState<SidebarSection>("profiles");
  const [profileFilter, setProfileFilter] = useState("");
  const [showSystemImport, setShowSystemImport] = useState(false);
  const [sysImportName, setSysImportName] = useState("main");
  const [sysImportMode, setSysImportMode] = useState<LaunchMode>("ide");

  const [showMemoryPanel, setShowMemoryPanel] = useState(false);
  const [memoryTab, setMemoryTab] = useState<"search" | "cards" | "settings">("search");
  const [chatQuery, setChatQuery] = useState("");
  const [chatHits, setChatHits] = useState<ChatSearchHit[]>([]);
  const [memoryCards, setMemoryCards] = useState<MemoryCard[]>([]);
  const [memTitle, setMemTitle] = useState("");
  const [memScope, setMemScope] = useState("global");
  const [memTags, setMemTags] = useState("");
  const [memContent, setMemContent] = useState("");

  const [enableMcpMemory, setEnableMcpMemory] = useState(true);
  const [enableRuPatch, setEnableRuPatch] = useState(false);
  const [geminiApiKey, setGeminiApiKey] = useState("");
  const [ruPatchStatus, setRuPatchStatus] = useState<RussianPatchStatus | null>(null);

  const [handoffData, setHandoffData] = useState<HandoffBundle | null>(null);
  const [handoffConversations, setHandoffConversations] = useState<
    ConversationSummary[]
  >([]);
  const [handoffTargetProfile, setHandoffTargetProfile] = useState("");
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
  const [showLogs, setShowLogs] = useState(false);

  const [newName, setNewName] = useState("");
  const [newMode, setNewMode] = useState<LaunchMode>("ide");
  const [newColor, setNewColor] = useState("#2b3a55");
  const [newProject, setNewProject] = useState("C:\\Projects");
  const [newChromeProfile, setNewChromeProfile] = useState("Profile 1");
  const [newBrowserPath, setNewBrowserPath] = useState("");
  const [newProfileProvider, setNewProfileProvider] = useState<
    "" | AntidetectProvider
  >("");
  const [newMostLoginId, setNewMostLoginId] = useState("");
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
      const [list, auto, intercept, notice, logList] = await Promise.all([
        invoke<ProfileStatus[]>("list_profiles"),
        invoke<boolean>("get_autostart"),
        invoke<boolean>("get_intercept_oauth"),
        invoke<string | null>("poll_oauth_notice"),
        invoke<string[]>("get_logs"),
      ]);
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
      .then((v) => setAppVersion(v))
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
    setNewMode(p.mode);
    setNewColor(p.titlebar_color);
    setNewProject(p.default_project);
    setNewChromeProfile(p.chrome_profile ?? "");
    setNewBrowserPath(p.browser_path ?? "");
    setNewProfileProvider(p.antidetect_provider ?? "");
    setNewMostLoginId(p.mostlogin_profile_id ?? "");
    setNewProxy(p.proxy ?? "");
    setNewTags((p.tags ?? []).join(", "));
    setShowProfileModal(true);
    setStatusMsg(
      `Копирование "${p.name}" — проверьте имя и нажмите «Сохранить»`
    );
  }

  function handleEditProfile(p: ProfileStatus) {
    setEditingOriginalName(p.name);
    setNewName(p.name);
    setNewMode(p.mode);
    setNewColor(p.titlebar_color);
    setNewProject(p.default_project);
    setNewChromeProfile(p.chrome_profile ?? "");
    setNewBrowserPath(p.browser_path ?? "");
    setNewProfileProvider(p.antidetect_provider ?? "");
    setNewMostLoginId(p.mostlogin_profile_id ?? "");
    setNewProxy(p.proxy ?? "");
    setNewTags((p.tags ?? []).join(", "));
    setShowProfileModal(true);
    setStatusMsg(`Редактирование профиля "${p.name}"`);
  }

  function handleOpenNewProfileModal() {
    setEditingOriginalName(null);
    setNewName("");
    setNewBrowserPath("");
    setNewProfileProvider("");
    setNewMostLoginId("");
    setNewProxy("");
    setNewTags("");
    setShowProfileModal(true);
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

  function handleLayoutChange(next: UiLayout) {
    setUiLayout(next);
    localStorage.setItem("antipod_ui_layout", next);
  }

  async function handleOpenMemoryPanel() {
    const next = !showMemoryPanel;
    setShowMemoryPanel(next);
    if (next) {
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
      } catch (err) {
        setStatusMsg(`Ошибка загрузки памяти: ${String(err)}`);
      }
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
        { name },
      );
      setHandoffConversations(convs);
      const targetConvId =
        conversationId ?? convs[0]?.conversation_id ?? undefined;
      const bundle = await invoke<HandoffBundle>("build_profile_handoff", {
        name,
        conversationId: targetConvId ?? null,
      });
      setHandoffData(bundle);
      const other = profiles.find((p) => p.name !== name);
      setHandoffTargetProfile(other ? other.name : "");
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
      });
      setHandoffData(bundle);
    } catch (err) {
      setStatusMsg(`Ошибка загрузки ветки: ${String(err)}`);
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
          mode: newMode,
          titlebarColor: newColor,
          defaultProject: newProject,
          chromeProfile: newChromeProfile.trim() || null,
          browserPath: newBrowserPath.trim() || null,
          antidetectProvider: newProfileProvider || null,
          mostloginProfileId: newMostLoginId.trim() || null,
          proxy: newProxy.trim() || null,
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
                  Профиль: {p.name}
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
                title="Эстафета: перенести контекст или ветку в другой аккаунт"
              >
                Эстафета / перенос ветки
              </button>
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
    <div className="container">
      <header className="header">
        <div>
          <h1>AntiPod</h1>
          <p className="subtitle">
            Изолированные профили Google Antigravity · Активное ОЗУ:{" "}
            <strong>{totalRamMb} MB</strong>
          </p>
        </div>
        <div className="header-actions">
          <label
            className="toggle"
            title="Перехватывать OAuth-ссылки из Antigravity IDE в буфер обмена и MostLogin"
          >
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
            <span>Автозапуск</span>
          </label>
          <select
            className="layout-select"
            value={uiLayout}
            onChange={(e) => handleLayoutChange(e.target.value as UiLayout)}
            title="Переключить вид главного окна"
          >
            <option value="grid">Вид: Сетка</option>
            <option value="sidebar">Вид: Сайдбар</option>
            <option value="table">Вид: Таблица</option>
          </select>
          <button
            type="button"
            className="btn-ghost"
            onClick={handleHideToTray}
            title="Свернуть окно в системный трей (крестик × закрывает программу полностью)"
          >
            В трей
          </button>
          <button onClick={handleOpenReleases} disabled={busy}>
            Релизы
          </button>
          <button
            type="button"
            className="btn-info"
            onClick={() => setShowAbout(true)}
            title="О программе"
          >
            ⓘ
          </button>
        </div>
      </header>

      {statusMsg && <div className="status">{statusMsg}</div>}

      <div className="toolbar">
        <button
          type="button"
          className="btn-primary"
          onClick={handleOpenNewProfileModal}
          disabled={busy}
          title="Создать новый изолированный профиль Antigravity"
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
          title="Остановить все запущенные окна Antigravity"
        >
          Остановить все
        </button>
        <button
          type="button"
          className={showMemoryPanel ? "btn-primary" : ""}
          onClick={handleOpenMemoryPanel}
          title="Общая память профилей, поиск по чатам и русификация IDE"
        >
          Память и русификация
        </button>
        <button
          type="button"
          onClick={() => setShowAntidetectModal(true)}
          disabled={busy}
          title="Подключение локального API антидетект-браузера (MostLogin, AdsPower, Dolphin и др.)"
        >
          Антидетект API
        </button>
        <div className="menu-wrap">
          <button
            type="button"
            onClick={() => setShowToolsMenu((prev) => !prev)}
            disabled={busy}
            title="Дополнительные инструменты, обновления, бэкап и импорт"
          >
            Инструменты ▾
          </button>
          {showToolsMenu && (
            <>
              <div
                className="menu-backdrop"
                onClick={() => setShowToolsMenu(false)}
              />
              <div className="menu-dropdown">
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
                  Инструменты AntiPod
                </div>
                <button
                  type="button"
                  onClick={() => {
                    setShowToolsMenu(false);
                    void handleTestAllProxies();
                  }}
                  disabled={testingKey !== null}
                  title="Проверить подключение всех настроенных прокси"
                >
                  Тест всех прокси
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setShowToolsMenu(false);
                    void handlePrepareAntigravityUpdate();
                  }}
                  title="Закрыть все окна Antigravity, откатить патч RU и запустить установщик обновления"
                >
                  Обновить Antigravity (1 клик)
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setShowToolsMenu(false);
                    setShowSystemImport(true);
                  }}
                  title="Перенести основной аккаунт Antigravity из системы в AntiPod"
                >
                  Импорт из системы
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setShowToolsMenu(false);
                    void handleExportBackup();
                  }}
                  title="Сохранить резервную копию profiles.toml и базы памяти в выбранную папку"
                >
                  Бэкап (профили + память)
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setShowToolsMenu(false);
                    void handleExportConfig();
                  }}
                  title="Экспортировать только profiles.toml"
                >
                  Экспорт конфига
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setShowToolsMenu(false);
                    void handleImportConfig();
                  }}
                  title="Импортировать профили из profiles.toml"
                >
                  Импорт конфига
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setShowToolsMenu(false);
                    handleToggleWatchMode();
                  }}
                  title="Автоматически проверять прокси у запущенных профилей и уведомлять о сбоях"
                >
                  {watchMode
                    ? "✓ Мониторинг прокси/сбоев: Вкл"
                    : "Мониторинг прокси/сбоев: Выкл"}
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setShowToolsMenu(false);
                    void handleCheckUpdates();
                  }}
                  disabled={checkingUpdate}
                  title="Проверить наличие новой версии AntiPod на GitHub"
                >
                  {checkingUpdate ? "Проверка обновлений..." : "Обновления AntiPod"}
                </button>
                <button
                  type="button"
                  onClick={() => {
                    setShowToolsMenu(false);
                    setShowLogs((prev) => !prev);
                  }}
                  title="Показать или скрыть журнал событий"
                >
                  {showLogs ? `Скрыть журнал (${logs.length})` : `Журнал событий (${logs.length})`}
                </button>
              </div>
            </>
          )}
        </div>
      </div>

      <div className={uiLayout === "sidebar" ? "sidebar-shell" : ""}>
        {uiLayout === "sidebar" && (
          <aside className="sidebar-nav">
            <button
              type="button"
              className={`sidebar-btn ${sidebarSection === "profiles" ? "active" : ""}`}
              onClick={() => setSidebarSection("profiles")}
            >
              Профили ({profiles.length})
            </button>
            <button
              type="button"
              className="sidebar-btn"
              onClick={handleOpenMemoryPanel}
            >
              Память и русификация
            </button>
            <button
              type="button"
              className="sidebar-btn"
              onClick={() => setShowAntidetectModal(true)}
            >
              Антидетекты (API)
            </button>
            <button
              type="button"
              className="sidebar-btn"
              onClick={handleOpenNewProfileModal}
            >
              + Добавить профиль
            </button>
            <button
              type="button"
              className={`sidebar-btn ${sidebarSection === "logs" ? "active" : ""}`}
              onClick={() => setSidebarSection("logs")}
            >
              Журнал ({logs.length})
            </button>
          </aside>
        )}

        <div className={uiLayout === "sidebar" ? "sidebar-main" : ""}>
          {(uiLayout !== "sidebar" || sidebarSection === "profiles") && (
            <>
              <div className="form-row" style={{ marginBottom: 12 }}>
                <input
                  type="text"
                  value={profileFilter}
                  onChange={(e) => setProfileFilter(e.target.value)}
                  placeholder="Быстрый поиск по имени, папке или прокси..."
                  title="Фильтрация списка профилей в реальном времени"
                />
                <select
                  value={profileSort}
                  onChange={(e) =>
                    handleSortChange(e.target.value as ProfileSort)
                  }
                  title="Сортировка профилей (первые 9 доступны по Ctrl+1..9)"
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

              {uiLayout === "table" ? (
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
                        <span className="badge">{p.mode.toUpperCase()}</span>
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
                    return (
                      <div className="card" key={p.name}>
                        <div className="card-head">
                          <div className="card-title">
                            <span
                              className="color-dot"
                              style={{ backgroundColor: p.titlebar_color }}
                            />
                            <strong>{p.name}</strong>
                            <span className="badge">{p.mode.toUpperCase()}</span>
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
                              Прокси: {p.proxy_display}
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

      {showAntidetectModal && (
        <div
          className="modal-backdrop"
          onClick={() => setShowAntidetectModal(false)}
        >
          <section
            className="modal-card"
            style={{ maxWidth: 680 }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="modal-head">
              <h2>Антидетект-браузер (Local API)</h2>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setShowAntidetectModal(false)}
                title="Закрыть"
              >
                ×
              </button>
            </div>
            <div className="form-row">
              <select
                value={provider}
                onChange={(e) =>
                  handleProviderChange(e.target.value as AntidetectProvider)
                }
                title="Выберите антидетект-браузер"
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
            </div>
            <div className="form-row" style={{ marginTop: 8 }}>
              <input
                type="password"
                value={mlApiToken}
                onChange={(e) => setMlApiToken(e.target.value)}
                placeholder="API-токен (если требуется, например Bearer xxx)"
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
          </section>
        </div>
      )}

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
                value={newMode}
                onChange={(e) => setNewMode(e.target.value as LaunchMode)}
              >
                <option value="ide">IDE</option>
                <option value="app">Standalone App</option>
              </select>
              <input
                type="text"
                value={newChromeProfile}
                onChange={(e) => setNewChromeProfile(e.target.value)}
                placeholder="Профиль Chrome (опц.)"
              />
              <input
                type="color"
                value={newColor}
                onChange={(e) => setNewColor(e.target.value)}
                title="Цвет заголовка окна"
              />
            </div>
            <div className="form-row">
              <select
                value={newProfileProvider}
                onChange={(e) =>
                  setNewProfileProvider(
                    e.target.value as "" | AntidetectProvider
                  )
                }
                title="Антидетект-браузер для этого профиля"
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
                placeholder={`${providerMeta(newProfileProvider || provider).label} profileId (опц.) — запускает профиль через Local API`}
              />
              {mlProfiles.length > 0 && (
                <select
                  value={newMostLoginId}
                  onChange={(e) => setNewMostLoginId(e.target.value)}
                  title={`Выбрать профиль из загруженного списка ${providerMeta(provider).label}`}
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
              {newMostLoginId && (
                <button
                  type="button"
                  className="btn-ghost"
                  onClick={() => setNewMostLoginId("")}
                  title="Отвязать профиль антидетекта"
                >
                  ×
                </button>
              )}
            </div>
            <div className="form-row">
              <input
                type="text"
                value={newBrowserPath}
                onChange={(e) => setNewBrowserPath(e.target.value)}
                placeholder="Браузер по умолчанию (опц.): путь к .exe, если не используется Local API"
              />
              <button type="button" onClick={handlePickBrowser}>
                Выбрать .exe
              </button>
              {newBrowserPath && (
                <button
                  type="button"
                  className="btn-ghost"
                  onClick={() => setNewBrowserPath("")}
                  title="Сбросить на автопоиск браузера"
                >
                  ×
                </button>
              )}
            </div>
            <div className="form-row">
              <input
                type="text"
                value={newProxy}
                onChange={(e) => setNewProxy(e.target.value)}
                placeholder="Прокси (опц.): http://user:pass@ip:port, socks5://user:pass@ip:port или ip:port:user:pass"
              />
              <button
                type="button"
                onClick={() =>
                  handleTestProxy(newProxy, "form", newName.trim() || "форма")
                }
                disabled={!newProxy.trim() || testingKey !== null}
                title="Проверить прокси до сохранения профиля"
              >
                {testingKey === "form" ? "Проверка..." : "Тест прокси"}
              </button>
            </div>
            <div className="form-row">
              <input
                type="text"
                value={newTags}
                onChange={(e) => setNewTags(e.target.value)}
                placeholder="Теги / группы через запятую (напр.: YouTube, Работа, Резерв)"
                title="Теги для быстрой фильтрации профилей на главном экране"
              />
            </div>
            <div className="form-row">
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

      {showMemoryPanel && (
        <div
          className="modal-backdrop"
          onClick={() => setShowMemoryPanel(false)}
        >
          <section
            className="modal-card"
            style={{ maxWidth: 760 }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="modal-head">
              <h2>Память, поиск по чатам и русификация IDE</h2>
              <button
                type="button"
                className="btn-ghost"
                onClick={() => setShowMemoryPanel(false)}
                title="Закрыть"
              >
                ×
              </button>
            </div>
            <div className="card-actions" style={{ marginBottom: 12 }}>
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
              <button
                type="button"
                className={memoryTab === "settings" ? "btn-primary" : ""}
                onClick={() => setMemoryTab("settings")}
              >
                MCP и Русификация
              </button>
            </div>

          {memoryTab === "search" && (
            <div>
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
              <div className="log-list" style={{ marginTop: 10 }}>
                {chatHits.length === 0 ? (
                  <div>
                    Ничего не найдено. Нажмите «Обновить индекс» для сканирования
                    всех профилей.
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
            <div>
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
                <div className="form-row">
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
              <div className="log-list" style={{ marginTop: 10 }}>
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

          {memoryTab === "settings" && (
            <div>
              <div className="form-row">
                <label className="toggle">
                  <input
                    type="checkbox"
                    checked={enableMcpMemory}
                    onChange={(e) => setEnableMcpMemory(e.target.checked)}
                  />
                  <span>
                    Встроенный MCP-сервер памяти (`antipod-memory` в
                    mcp_config.json каждого профиля)
                  </span>
                </label>
              </div>
              <div className="form-row">
                <input
                  type="password"
                  value={geminiApiKey}
                  onChange={(e) => setGeminiApiKey(e.target.value)}
                  placeholder="Gemini API Key (опц.) — для сжатия «Эстафеты» (0% квоты IDE)"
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
          )}
        </section>
        </div>
      )}

      {((uiLayout === "sidebar" && sidebarSection === "logs") ||
        (uiLayout !== "sidebar" && showLogs)) && (
        <section className="log-panel">
          <div className="log-head">
            <h2>Журнал событий</h2>
            <button
              type="button"
              className="btn-ghost"
              onClick={handleClearLogs}
            >
              Очистить
            </button>
          </div>
          <div className="log-list">
            {logs.length === 0 ? (
              <div>Событий пока нет.</div>
            ) : (
              logs.map((line, idx) => <div key={idx}>{line}</div>)
            )}
          </div>
        </section>
      )}
        </div>
      </div>

      {handoffData && (
        <div
          className="modal-backdrop"
          onClick={() => setHandoffData(null)}
        >
          <div
            className="modal-card"
            style={{ maxWidth: 640 }}
            onClick={(e) => e.stopPropagation()}
          >
            <div className="modal-head">
              <h2>Эстафета контекста ({handoffData.profile_name})</h2>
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
              Собрано сообщений: {handoffData.transcript_messages} · артефактов:{" "}
              {handoffData.source_files} · карточек памяти:{" "}
              {handoffData.memory_cards_used}. Скопируйте конспект и вставьте в
              новый чат другого аккаунта.
            </p>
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
                      Перейти в: {p.name} (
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
              <button
                type="button"
                className="btn-ghost"
                onClick={handleCopyConversationFiles}
                disabled={
                  !handoffTargetProfile || !handoffData.conversation_id
                }
                title="Физически скопировать папку ветки (brain + название) в выбранный профиль"
              >
                Перенести ветку
              </button>
              <button
                type="button"
                className="btn-primary"
                onClick={handleCopyHandoffAndSwitch}
              >
                Копировать и перейти
              </button>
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
