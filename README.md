<div align="center">

<img src="assets/banner.svg" alt="AntiPod Banner" width="100%" />

# AntiPod

**Native Rust + Tauri v2 launcher and profile manager for running multiple isolated Google Antigravity instances on Windows**

🌐 **Language:** **English** | [Русский](README.ru.md)

[![Release](https://img.shields.io/github/v/release/pirotehnikng-cloud/antipod?color=2e8540&label=Release)](https://github.com/pirotehnikng-cloud/antipod/releases)
[![Downloads](https://img.shields.io/github/downloads/pirotehnikng-cloud/antipod/total?color=2e8540&label=Downloads)](https://github.com/pirotehnikng-cloud/antipod/releases)
[![Windows Build](https://img.shields.io/github/actions/workflow/status/pirotehnikng-cloud/antipod/release.yml?label=Windows%20Build)](https://github.com/pirotehnikng-cloud/antipod/actions)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20(x64)-0078D6?logo=windows)](https://github.com/pirotehnikng-cloud/antipod/releases)
[![License](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)

[Download Windows Release](https://github.com/pirotehnikng-cloud/antipod/releases/latest) · [Release Features](#-release-features-v300) · [Quick Start](#-quick-start) · [CLI Tool](#-command-line-interface-antipod-cli) · [Changelog](CHANGELOG.md)

</div>

---

**AntiPod** lets you run multiple isolated **Google Antigravity** windows (**IDE** or **Standalone App** mode) simultaneously under separate Google accounts without session, cookie, cache, or network conflicts. Built in pure Rust with minimal RAM overhead and full portable mode support.

<div align="center">

### Initial Tests: Running Two Isolated Antigravity Instances Side-by-Side

![AntiPod initial tests — two isolated Google Antigravity windows](assets/first-test.png)

*Two concurrent Google Antigravity instances running with isolated `user-data-dir`, environment variables, and independent sessions managed by AntiPod.*

</div>

---

## ✨ Release Features (`v3.5.0`)

Click any section below to expand full details and configuration options:

<details open>
<summary><b>1. Full Profile Isolation, Launch Modes (IDE / Standalone App) & Window Focus</b></summary>
<br>

- **Dedicated Data Directories:** Each profile gets an isolated folder under `AntiPodProfiles/<profile_name>/` (`user-data`, `home`, and optional `extensions` / `chrome-data`).
- **Dual Launch Modes:**
  - `ide` — full **Antigravity IDE** code editor with isolated user settings, themes, and project workspace.
  - `app` — standalone **Antigravity App** window focused on agent conversations.
- **Visual Window Identification:** Per-profile titlebar color customization (`titlebar_color`) injected into `settings.json` to easily distinguish active accounts.
- **One-Click Window Focus:** Each running profile card provides a **Focus** button that restores (if minimized) and brings that account's Antigravity window directly to the foreground.
- **Automatic Git Worktrees:** When opening the same Git repository across multiple profiles simultaneously, AntiPod automatically creates a separate `git worktree` for secondary profiles to prevent `.git/index.lock` conflicts.
- **Process Tree Management & RAM Monitoring:** Real-time memory and process count tracking per profile; clicking **Stop** cleanly terminates the entire Windows Job Object process tree.

</details>

<details>
<summary><b>2. Built-in Local Proxy Bridge (HTTP / HTTPS / SOCKS5 with Authentication)</b></summary>
<br>

- **Authenticated Proxy Support for Chromium:** Chromium-based apps do not accept `username:password` credentials inside `--proxy-server`. AntiPod spins up a dedicated local TCP proxy bridge on `127.0.0.1` per profile, automatically handling `Proxy-Authorization` headers and SOCKS5 handshakes.
- **DNS Leak Prevention:** Passes `--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1` so DNS resolution is routed through the tunnel rather than leaking locally.
- **Supported Proxy Formats:**
  - `http://user:pass@ip:port`
  - `https://user:pass@ip:port`
  - `socks5://user:pass@ip:port` (or `socks5h://...`)
  - `ip:port:user:pass` (shorthand format, defaults to HTTP)
  - `http://ip:port` or `socks5://ip:port` (unauthenticated)
- **"Test Proxy" Button:** Verifies proxy connectivity directly from the profile card or edit form before launching, detects authentication failures (`HTTP 407`), and displays **external IP, country, city, and latency (ms)**.

</details>

<details>
<summary><b>3. Universal Antidetect Browser Integration (Local API) & Custom .exe</b></summary>
<br>

- **Unified Antidetect Browser (Local API) Panel:** Choose your browser from the dropdown and AntiPod automatically fills in its default local API endpoint:
  - **MostLogin** (`http://127.0.0.1:30898`)
  - **AdsPower** (`http://127.0.0.1:50325`)
  - **Dolphin{anty}** (`http://127.0.0.1:3001`)
  - **Octo Browser** (`http://127.0.0.1:58888`)
  - **GoLogin** (`http://127.0.0.1:36912`)
  - **BitBrowser** (`http://127.0.0.1:54345`)
  - **Undetectable** (`http://127.0.0.1:25325`)
  - **Linken Sphere** (`http://127.0.0.1:40080`)
  - **Multilogin** (`http://127.0.0.1:35000`)
- **One-Click Profile Management:**
  - **Load Profiles** queries the selected antidetect Local API and populates the profile binding dropdown (manual `profileId` / `user_id` / `uuid` entry is also supported).
  - Profile card buttons launch and close the bound browser profile directly via its Local API.
- **Custom Browser Executable (`.exe`):** Point any profile to an antidetect browser or portable browser executable. Non-Chromium launchers are started cleanly without conflicting `--user-data-dir` flags.
- **Automatic Browser Discovery:** If no custom path or antidetect ID is configured, AntiPod automatically detects installed browsers in order: `Google Chrome → Microsoft Edge → Brave → Firefox`.

</details>

<details>
<summary><b>4. Automatic OAuth Link Interception to Clipboard & Antidetect Browsers</b></summary>
<br>

- **No System Default Browser Changes:** When **Intercept OAuth** is enabled in the top bar, AntiPod configures `workbench.externalBrowser` inside the profile's `IDE` `settings.json` to point to `AntiPod.exe` and passes the profile name via `ANTIPOD_PROFILE`.
- **Instant Background Handling:** Clicking Sign In inside Antigravity IDE routes the OAuth URL to a headless `AntiPod.exe` invocation (without spawning a second GUI window):
  1. Copies the OAuth URL straight to the Windows clipboard.
  2. If an **antidetect browser** profile is bound, opens the URL directly inside the active profile window via its CDP port (`/json/new`) or launches the profile via Local API.
  3. Reports the interception status in the AntiPod notification bar.

</details>

<details>
<summary><b>5. Portable Mode, System Tray, Autostart & Upgrading</b></summary>
<br>

- **True Portable Mode & Safe Upgrades:** Place an empty `portable.flag` file (or an existing `profiles.toml`) next to `AntiPod.exe` to store all profiles, settings, and `state.json` locally in the application folder without touching `%APPDATA%`. To upgrade to a new release, replace **only `AntiPod.exe`** and keep `portable.flag`, `profiles.toml`, `state.json`, and `AntiPodProfiles/` untouched.
- **System Tray Integration:** Closing the main window minimizes AntiPod to the Windows system tray (with guaranteed icon initialization and minimized-window restore on click), allowing one-click profile launch/stop with live RAM usage, stopping all instances at once, and toggling Windows startup (`--minimized`).
- **About (`ⓘ`) & 1-Click Self-Update:** Clean dark slate interface displaying live build version, license, repository link, GitHub release update checking, and **1-click self-update** for portable `AntiPod.exe`.
- **Clean Exit & Optional Hide-to-Tray:** Clicking `×` closes AntiPod cleanly without leaving background processes; a dedicated **To Tray** header button minimizes to the system tray on demand.

</details>

<details>
<summary><b>6. Batch Actions, Cache Cleanup, Export/Import & Event Log</b></summary>
<br>

- **Per-Profile Antidetect Provider:** Assign a specific antidetect browser per profile (e.g., MostLogin for one profile and AdsPower for another) or inherit the global default.
- **Batch Toolbar:** **Launch All**, **Stop All**, and **Test All Proxies** buttons with live proxy status badges (IP, country, latency, or error) displayed directly on each card.
- **Duplicate & Cache Cleanup:** **Copy** pre-fills the form from an existing profile; **Cache** clears heavy Chromium/Electron cache folders (`Cache`, `Code Cache`, `GPUCache`, `logs`) without touching cookies or login sessions.
- **Export / Import Config:** Back up and restore `profiles.toml` using native file dialogs.
- **Import System Account:** Migrate your existing system Antigravity installation (`%APPDATA%\Antigravity`, `~/.gemini`, and extensions) into an isolated AntiPod profile in one click without copying heavy caches.
- **Tray Submenus & Event Log:** Running profiles in the system tray expose **Focus Window** and **Stop** actions, alongside a collapsible **Event Log** panel in the UI.

</details>

<details>
<summary><b>7. Cross-Profile Search, Shared MCP Memory, Handoff &amp; Optional Russian Patch</b></summary>
<br>

- **Cross-Profile Chat & Artifact Search (SQLite FTS5):** Built-in `antipod_memory.db` indexes conversations and artifacts across all isolated profiles for instant search and 1-click window focus.
- **Built-In MCP Memory Server (`antipod-memory`):** Lightweight Rust stdio MCP server (`AntiPod.exe --mcp-memory` / `antipod mcp-memory`) automatically registered in every profile's `mcp_config.json` (`memory_search`, `memory_save`, `memory_list`, `memory_delete`).
- **Account Handoff (Relay):** When one account hits limits, click **Эстафета** to bundle the latest conversation artifacts and memory cards (with optional compression via your own free Gemini API key — `0%` IDE quota) and switch to another profile.
- **Optional Reversible Russian IDE Patch:** Opt-in patcher for Antigravity IDE (`workbench.desktop.main.js` with automatic `.antipod.bak` backup and 1-click rollback) plus `locale.json` (`ru`) support.

</details>

<details>
<summary><b>8. v3 Shell, Workspaces, Proxy Pool, Branch Copy &amp; 1-Click Antigravity Update (`v3.0.0`)</b></summary>
<br>

- **New `v3 Shell` Workspace:** Clean dark-slate UI with a Top Bar (`Ctrl+K` Command Palette, global health indicator, `To Tray` button) and left navigation rail (**Workspaces**, **Engines**, **Proxy Pool**, **Memory**, **Store preview**, **Activity**, **Settings**).
- **Workspaces View:** Pin project folders with dedicated `antipod-memory` scopes and auto-discover workspace paths from your profiles with 1-click launch/focus.
- **Named Proxy Pool (`Proxies`):** Store, annotate, and batch-test reusable proxies in a central pool; when creating or editing a profile, choose **Pick from Pool** or **Manual Entry**, with automatic shared-proxy conflict warnings and retry on test timeouts.
- **Profile Tags, 5h Activity Stats & Hotkeys:** Assign comma-separated `#tags` for 1-click filtering, view per-profile conversation counts and 5-hour activity steps, use **`Ctrl+1..9`** to focus or launch profiles, and enable background proxy/crash monitoring.
- **Physical Branch Copy & 1-Click Antigravity Updater:** Copy full conversation folders (`brain`, renamed titles from `annotations/*.pbtxt`, and `conversation_summaries.db` entries with `app_data_dir` rewrite) between profiles, plus a **1-click Antigravity Update** button (kills locking processes, rolls back the RU patch, and launches the pending installer).

</details>

<details>
<summary><b>9. Multi-Vendor Engines, Quick Account Switch, Neutral Handoff &amp; Opt-In SSH (`v3.1.0`)</b></summary>
<br>

- **Multi-Engine Profiles:** Alongside **Antigravity (`AG`)**, launch isolated profiles for **OpenCode (`OC`)**, **Claude Code (`CC`)**, **Cursor (`CR`)**, **Codex (`CX`)**, or a **Custom CLI (`CLI`)** with custom commands, API-key `KEY=VALUE` environment overrides, proxy variables, and automatic `antipod-memory` MCP registration (`opencode.json`, `.claude.json`, `.cursor/mcp.json`, `.codex/config.toml`).
- **Quick Account Switch (1 Click):** When one account hits quota, click **Эстафета → Сменить аккаунт (1 клик)** to copy the prompt, transfer branch files, launch/focus the target profile, and optionally stop the old one.
- **Cross-Vendor Neutral Handoff:** Switch between Antigravity format and a neutral Markdown snapshot (`Goal / Files / Done / Next Step / Rules`) to pass tasks cleanly between Antigravity, OpenCode, Claude Code, Cursor, and Codex.
- **Opt-In SSH Access (`Connect SSH`):** Profiles are strictly isolated from `~/.ssh` by default; connect or disconnect SSH keys explicitly via a button in the profile `⋮` menu or during handoff (never automatic).

</details>

<details>
<summary><b>10. AntiPod Store: SKILL.md &amp; MCP Catalog, Permissions Drawer &amp; Custom Skills (`v3.2.0`)</b></summary>
<br>

- **Curated Skills & MCP Registry:** Built-in catalog of ready-to-use `SKILL.md` workflows (Senior Code Review, YouTube Shorts Scriptwriter, Safe Git Release, Rust + Tauri v2 Debugger, Compact Handoff) and MCP servers (`context7`, `github`, `playwright`, `antipod-memory`) with local caching in `store_cache/`.
- **Permissions, Token Budget & Filters:** Every item displays required permissions (`Файлы`, `Сеть`, `Терминал`, `API-ключ`), approximate token weight, and installed profile count; filter quickly via pills (`All`, `Skills`, `MCP`, `My Skills`, `Installed`), search bar, or `Ctrl+K` Command Palette.
- **Slide-Over Drawer (`profile:` / `tag:` / `global`):** Inspect full `SKILL.md` or MCP launch commands, fill optional environment keys (e.g. `GITHUB_PERSONAL_ACCESS_TOKEN`), and install or uninstall across a single profile, a `#tag` group, or globally in 1 click (supports Antigravity, OpenCode, Claude Code, Cursor, Codex, and Custom CLI configs).
- **Save as Skill (`SKILL.md`):** Convert any prompt or workflow directly into a reusable custom skill saved in `store_custom_skills.json`.

</details>

<details>
<summary><b>11. Team Mode (MCP Task Queue), Git Worktree Merge &amp; Config Snapshots (`v3.3.0`)</b></summary>
<br>

- **Shared Team Task Queue (`antipod-memory` MCP + GUI):** Built-in `agent_tasks` SQLite queue with atomic task claiming (`task_create`, `task_list`, `task_claim`, `task_done`) so parallel agents across any vendor coordinate work without duplicates, manageable directly from the new **Team** (`Команда`) view.
- **Git Worktree Manager & 1-Click `Merge`:** Inspect all active `git worktree` branches per repository (dirty file count, ahead commits) and safely merge an agent's branch (`git merge --no-ff`) back into the main branch with optional worktree cleanup.
- **Automatic Config Snapshots & Rollback:** Automatically captures `profiles.toml`, `store_custom_skills.json`, and per-profile MCP configs into `snapshots/` before Store changes (or manually in **Settings**) with 1-click config restore.
- **Upgraded `Ctrl+K` & Background Release Check:** Search Projects, Memory cards, and Team tasks right inside `Ctrl+K`, plus automatic background update indicator in the Top Bar.

</details>

<details>
<summary><b>12. Team 2.0 Orchestrator: Squad Slots, Kanban, Worktree Topology SVG, File Locks &amp; Project Brief (`v3.4.0`)</b></summary>
<br>

- **Visual Agent Slots & 5h Quota Balancer:** Live squad cards display each profile's engine badge, suggested role (`Architect`, `Coder`, `Reviewer`), 5-hour quota progress bar, and an **Auto-Distribute (`⚡`)** button that routes open tasks to the least-loaded compatible engine.
- **4-Column Kanban Board:** Tasks flow visually across **Open → In Progress → Review / Merge → Done** with soft file locks (`claimed_files`) and pipeline relay hints (`pipeline_next`).
- **SVG Worktree Topology & Conflict Guard:** Dynamic branch diagram of active `git worktree` checkouts, automatic cross-branch file overlap warnings before `Merge`, plus MCP `file_locks` visibility.
- **Pinned Project Briefing & Live Team Feed:** Shared `project_brief_get` / `project_brief_set` rules in `antipod-memory` MCP so newly switched accounts inherit project goals instantly, alongside a live SQLite team event timeline.

</details>

<details>
<summary><b>13. Bilingual UI (RU / EN) with Windows Locale Auto-Detection (`v3.5.0`)</b></summary>
<br>

- **Top Bar `RU | EN` Switcher:** Switch the entire AntiPod GUI and Windows System Tray menu between **Russian** and **English** in one click right from the Top Bar.
- **First-Launch Windows Auto-Detection:** Automatically detects the active Windows locale (`HKCU\Control Panel\International\LocaleName` and WebView `navigator.language`) on first launch (`profiles.toml` `ui_language` + `localStorage`) so English Windows users start in English and Russian users start in Russian.

</details>

<details>
<summary><b>14. Built-in API Agent (DeepSeek, OpenRouter, Promo APIs &amp; `providers.json` Import) (`v3.6.0`)</b></summary>
<br>

- **Universal API Keys & Promo Sites Registry (`API Agent` tab):** Add any OpenAI-compatible provider (presets for **DeepSeek**, **OpenRouter**, **Groq**, **NVIDIA NIM**, **Google AI Studio**, **Ollama Local**, or custom promo websites) with **Base URL**, **Model ID**, **API Key**, and a clickable **Site ↗** promo/billing dashboard link.
- **1-Click `Custom Models` Import (`providers.json`):** Automatically scans and imports saved providers and keys from Antigravity Custom Models across your system and isolated profiles.
- **Built-in Autonomous Tool-Calling Agent (No External OpenCode Required):** Runs tasks directly inside your chosen workspace folder with path-sandboxed tools (`list_dir`, `read_file`, `search_text`, optional `write_file`/`edit_file` and `run_command`), shared `antipod-memory` read/write, Team 2.0 task linking, `ProxyBridge` proxy routing, and automatic fallback for endpoints without function calling.
- **Optional CLI Profile Binding:** Bind any saved API provider to a profile to automatically inject `OPENAI_API_KEY`, `OPENAI_BASE_URL`, and `OPENAI_MODEL` on CLI launch.

</details>

<details>
<summary><b>15. Built-in IDE &amp; AI Agents Installer with Proxy Support (`v3.7.0`)</b></summary>
<br>

- **All-in-One Environment Setup (`Installer` tab):** Install **Google Antigravity**, **Cursor**, **Kiro**, **VS Code**, **Windsurf**, **Claude Code**, **OpenAI Codex CLI**, **Gemini CLI**, **OpenCode CLI**, **Goose CLI**, **Aider**, **DeepCode CLI (DeepSeek)**, **Ollama**, **Git**, **Node.js LTS**, and **`uv`** directly from AntiPod on a fresh Windows machine (`winget`, `npm`, `uv`/`pip`, or official download).
- **Proxy Pool Routing:** Select any HTTP/HTTPS/SOCKS5 proxy from your Pool to route `winget --proxy`, `npm`, and `uv` installs through `ProxyBridge`, then click **+ Profile** right on any installed card.

</details>

---

## 🚀 Quick Start

1. Download the latest **`AntiPod-v3.8.1-windows-x64-portable.zip`** from [Releases](https://github.com/pirotehnikng-cloud/antipod/releases/latest) and extract it to a folder (e.g. `C:\AntiPod`).
2. *(Optional)* Keep `portable.flag` next to `AntiPod.exe` to run in portable mode.
3. Launch `AntiPod.exe`.
4. *(For Antidetect Browser users)* Open **Settings → Antidetect Browser (Local API)**, select your provider (MostLogin, AdsPower, Dolphin{anty}, Octo, GoLogin, BitBrowser, Undetectable, Linken Sphere, or Multilogin), enter your API token if required, and click **Load Profiles**.
5. *(Optional)* Add reusable proxies in **Proxies** (**Proxy Pool**) and test them.
6. In **Engines → + Profile**, enter a profile name, choose `IDE` or `Standalone App`, bind an antidetect profile (or pick a custom `.exe` browser), pick a proxy from the pool or enter one manually, add optional tags, and click **Save**.
7. Click **Launch** to start an isolated Google Antigravity instance (`Ctrl+1..9` for quick focus/launch, `Ctrl+K` for Command Palette).

---

## 💻 Command-Line Interface (`antipod-cli`)

AntiPod includes `antipod.exe` for managing profiles from PowerShell or automated scripts:

<details>
<summary><b>Show CLI Commands</b></summary>
<br>

```powershell
# Generate a starter profiles.toml configuration file
antipod init

# List all configured profiles, bound browsers, and proxies
antipod list

# Launch an isolated Antigravity profile (with automatic local proxy bridge)
antipod launch work

# Open the bound MostLogin profile or browser for OAuth
antipod browser work

# Fetch and list profiles from MostLogin Local API
antipod mostlogin-list

# Test proxy connectivity by profile name or direct proxy URL
antipod test-proxy work
antipod test-proxy "socks5://user:pass@1.2.3.4:1080"

# Terminate the profile process tree
antipod stop work
```

</details>

---

## 🔒 Security, SmartScreen & Verification

All release executables (`AntiPod.exe`, `antipod.exe`, `.msi`, `-setup.exe`) are **open-source (Apache-2.0)** and built publicly on **GitHub Actions** — never uploaded from a private machine.

<details>
<summary><b>How to verify downloads &amp; why Windows SmartScreen may appear</b></summary>
<br>

- **Windows SmartScreen:** Open-source projects without a paid EV Code Signing Certificate may trigger a *"Windows protected your PC"* prompt on first run. Click **More info → Run anyway**, or verify the file first using the steps below.
- **SHA-256 & VirusTotal:** Every release includes `SHA256SUMS.txt` and direct **VirusTotal** links in the release notes. You can verify your downloaded file locally in PowerShell:
  ```powershell
  Get-FileHash .\AntiPod.exe -Algorithm SHA256
  ```
- **Build from Source:** You can inspect the entire Rust + TypeScript codebase and compile it yourself:
  ```powershell
  cargo build -p antipod-cli --release
  cd crates/antipod-gui; npm install; npx tauri build
  ```

</details>
