use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use anyhow::Result;
use clap::{Parser, Subcommand};

use antipod_core::{
    config_path, launch_detached_with_proxy, list_mostlogin_profiles, load_config, mask_proxy_str,
    measure_many, open_browser_for_profile, open_mostlogin_profile, save_config,
    stop_detached_by_name, test_proxy, AppConfig, ProxyBridge, ProxyConfig,
};

#[derive(Parser)]
#[command(
    name = "antipod",
    version,
    about = "Isolated multi-account launcher for Google Antigravity on Windows"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Создать стартовый конфиг profiles.toml
    Init {
        #[arg(long)]
        force: bool,
    },
    /// Показать список настроенных профилей
    List,
    /// Запустить изолированный профиль Antigravity
    Launch {
        name: String,
        #[arg(short, long)]
        project: Option<PathBuf>,
    },
    /// Открыть привязанный браузер (MostLogin API, антидетект, Chrome, Edge, Firefox)
    #[command(visible_alias = "browser")]
    Chrome {
        name: String,
        #[arg(short, long)]
        url: Option<String>,
    },
    /// Показать список профилей из MostLogin Local API
    MostloginList,
    /// Проверить прокси по имени профиля или по адресу (http://... / socks5://...)
    TestProxy { target: String },
    /// Остановить дерево процессов запущенного профиля
    Stop { name: String },
    /// Запустить встроенный MCP-сервер памяти (stdio JSON-RPC)
    McpMemory,
}

fn start_proxy_bridge(raw_proxy: Option<&str>) -> Result<Option<ProxyBridge>> {
    let Some(raw) = raw_proxy.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    let proxy_cfg = ProxyConfig::parse(raw)?;
    let bridge = ProxyBridge::start(proxy_cfg.clone())?;
    println!(
        "[PROXY] Локальный мост {} -> {}",
        bridge.local_url(),
        proxy_cfg.masked_display()
    );
    Ok(Some(bridge))
}

fn wait_until_exit(pid: u32) {
    loop {
        thread::sleep(Duration::from_secs(2));
        let stats = measure_many(&[pid]);
        if !stats.get(&pid).is_some_and(|m| m.alive) {
            break;
        }
    }
}

fn main() -> Result<()> {
    if std::env::args().any(|a| a == "--mcp-memory") {
        antipod_core::run_mcp_memory_server()?;
        return Ok(());
    }
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { force } => {
            let path = config_path()?;
            if path.exists() && !force {
                println!(
                    "Конфиг уже существует: {}\nИспользуй --force для перезаписи.",
                    path.display()
                );
                return Ok(());
            }
            let saved = save_config(&AppConfig::default())?;
            println!("[OK] Конфиг создан: {}", saved.display());
        }
        Commands::List => {
            let cfg = load_config()?;
            if cfg.profiles.is_empty() {
                println!("Профили не настроены. Выполни: antipod init");
                return Ok(());
            }
            println!(
                "{:<14} {:<5} {:<9} {:<18} {:<26} {}",
                "ПРОФИЛЬ", "РЕЖИМ", "ЦВЕТ", "БРАУЗЕР", "ПРОКСИ", "ПРОЕКТ"
            );
            for p in &cfg.profiles {
                let browser_col = if let Some(ml_id) = p
                    .mostlogin_profile_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    let short: String = ml_id.chars().take(10).collect();
                    format!("ML:{short}")
                } else {
                    p.browser_path
                        .as_deref()
                        .and_then(|bp| bp.file_name())
                        .and_then(|n| n.to_str())
                        .or(p.chrome_profile.as_deref())
                        .unwrap_or("auto")
                        .to_string()
                };
                let eff_proxy = cfg.effective_proxy(p);
                let proxy_col =
                    mask_proxy_str(eff_proxy.as_deref()).unwrap_or_else(|| "-".to_string());
                println!(
                    "{:<14} {:<5} {:<9} {:<18} {:<26} {}",
                    p.name,
                    format!("{:?}", p.mode).to_lowercase(),
                    p.titlebar_color,
                    browser_col,
                    proxy_col,
                    p.default_project.display()
                );
            }
        }
        Commands::Launch { name, project } => {
            let cfg = load_config()?;
            let profile = cfg
                .profiles
                .iter()
                .find(|p| p.name == name)
                .ok_or_else(|| anyhow::anyhow!("Профиль '{name}' не найден"))?;

            let eff_proxy = cfg.effective_proxy(profile);
            let bridge = start_proxy_bridge(eff_proxy.as_deref())?;
            let local_proxy = bridge.as_ref().map(ProxyBridge::local_url);

            let inst = launch_detached_with_proxy(&cfg, &name, project, local_proxy.as_deref())?;
            let pid = inst.pid();
            println!(
                "[RUN] Профиль '{}' запущен (PID: {pid})",
                inst.profile_name()
            );

            if let Some(_keep_alive) = bridge {
                println!(
                    "Прокси-мост активен. Не закрывай это окно терминала, пока работает профиль."
                );
                wait_until_exit(pid);
            }
        }
        Commands::Chrome { name, url } => {
            let cfg = load_config()?;
            let profile = cfg
                .profiles
                .iter()
                .find(|p| p.name == name)
                .ok_or_else(|| anyhow::anyhow!("Профиль '{name}' не найден"))?;

            if let Some(ml_id) = profile
                .mostlogin_profile_id
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                let info = open_mostlogin_profile(
                    Some(&cfg.mostlogin_api_url),
                    cfg.mostlogin_api_token.as_deref(),
                    ml_id,
                    url.as_deref(),
                )?;
                println!(
                    "[MOSTLOGIN] Открыт профиль '{}' (ID: {}, PID: {:?}, Port: {:?})",
                    name, ml_id, info.pid, info.port
                );
                return Ok(());
            }

            let eff_proxy = cfg.effective_proxy(profile);
            let bridge = start_proxy_bridge(eff_proxy.as_deref())?;
            let local_proxy = bridge.as_ref().map(ProxyBridge::local_url);
            let chrome_data = cfg.profiles_root.join(&profile.name).join("chrome-data");
            let isolated_dir = local_proxy.as_ref().map(|_| chrome_data.as_path());

            let pid = open_browser_for_profile(
                profile.browser_path.as_deref(),
                profile.chrome_profile.as_deref(),
                url.as_deref(),
                local_proxy.as_deref(),
                isolated_dir,
            )?;
            println!(
                "[BROWSER] Запущен браузер для профиля '{}' (PID: {pid})",
                name
            );

            if let Some(_keep_alive) = bridge {
                println!(
                    "Прокси-мост активен. Закрой окно браузера или нажми Ctrl+C для завершения."
                );
                wait_until_exit(pid);
            }
        }
        Commands::MostloginList => {
            let cfg = load_config()?;
            let profiles = list_mostlogin_profiles(
                Some(&cfg.mostlogin_api_url),
                cfg.mostlogin_api_token.as_deref(),
            )?;
            if profiles.is_empty() {
                println!("MostLogin вернул пустой список профилей.");
                return Ok(());
            }
            println!("{:<36} {}", "PROFILE ID", "ИМЯ");
            for p in profiles {
                println!("{:<36} {}", p.id, p.name);
            }
        }
        Commands::TestProxy { target } => {
            let raw_proxy = match load_config() {
                Ok(cfg) => cfg
                    .profiles
                    .iter()
                    .find(|p| p.name == target)
                    .and_then(|p| cfg.effective_proxy(p))
                    .unwrap_or(target),
                Err(_) => target,
            };

            let parsed = ProxyConfig::parse(&raw_proxy)?;
            println!("[TEST] Проверяем {} ...", parsed.masked_display());
            let res = test_proxy(&parsed)?;
            let city_part = if res.city.is_empty() {
                String::new()
            } else {
                format!(", {}", res.city)
            };
            println!(
                "[OK] IP: {} | {} ({}){} | {} мс",
                res.ip, res.country, res.country_code, city_part, res.latency_ms
            );
        }
        Commands::Stop { name } => {
            stop_detached_by_name(&name)?;
            println!("[STOP] Профиль '{}' остановлен", name);
        }
        Commands::McpMemory => {
            antipod_core::run_mcp_memory_server()?;
        }
    }

    Ok(())
}
