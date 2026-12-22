use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::{load_state, save_state, AppConfig, LaunchMode, ProfileConfig};
use crate::discovery::resolve_antigravity_exe;
use crate::isolation::{apply_isolation_env, prepare_profile_dirs};
use crate::job::{kill_process_tree, make_managed_job, JobObject};
use crate::mcp::sync_mcp_memory_config;
use crate::oauth::apply_external_browser_setting;
use crate::russian_patch::apply_profile_locale;
use crate::theme::apply_titlebar_color;
use crate::worktree::{git_repo_root, resolve_project_workspace};
use crate::CoreError;

pub struct RunningInstance {
    profile_name: String,
    pid: u32,
    job: Option<JobObject>,
}

impl RunningInstance {
    pub fn pid(&self) -> u32 {
        self.pid
    }

    pub fn profile_name(&self) -> &str {
        &self.profile_name
    }

    pub fn terminate(self) -> Result<(), CoreError> {
        let res = match self.job {
            Some(ref job) => job.terminate(),
            None => kill_process_tree(self.pid),
        };
        unregister_runtime_state(&self.profile_name);
        res
    }
}

pub fn launch_by_name(cfg: &AppConfig, name: &str) -> Result<RunningInstance, CoreError> {
    launch_profile_internal(cfg, name, None, true, None)
}

pub fn launch_by_name_with_proxy(
    cfg: &AppConfig,
    name: &str,
    proxy_url: Option<&str>,
) -> Result<RunningInstance, CoreError> {
    launch_profile_internal(cfg, name, None, true, proxy_url)
}

pub fn launch_detached(
    cfg: &AppConfig,
    name: &str,
    project_override: Option<PathBuf>,
) -> Result<RunningInstance, CoreError> {
    launch_profile_internal(cfg, name, project_override, false, None)
}

pub fn launch_detached_with_proxy(
    cfg: &AppConfig,
    name: &str,
    project_override: Option<PathBuf>,
    proxy_url: Option<&str>,
) -> Result<RunningInstance, CoreError> {
    launch_profile_internal(cfg, name, project_override, false, proxy_url)
}

pub fn stop_detached_by_name(name: &str) -> Result<(), CoreError> {
    let mut state = load_state();
    let pid = state
        .pids
        .remove(name)
        .ok_or_else(|| CoreError::Process(format!("Профиль '{name}' не найден среди активных")))?;
    state.active_repos.remove(name);
    let _ = save_state(&state);
    kill_process_tree(pid)
}

pub fn unregister_runtime_state(profile_name: &str) {
    let mut state = load_state();
    state.pids.remove(profile_name);
    state.active_repos.remove(profile_name);
    let _ = save_state(&state);
}

fn ensure_windows_user_dirs(home_dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(home_dir)?;

    let real_home = std::env::var_os("USERPROFILE").map(PathBuf::from);

    for folder in ["Desktop", "Documents", "Downloads"] {
        let link_path = home_dir.join(folder);
        if fs::symlink_metadata(&link_path).is_ok() {
            continue;
        }

        let mut linked = false;

        #[cfg(windows)]
        if let Some(ref real_profile) = real_home {
            let target_path = real_profile.join(folder);
            if target_path.exists() && target_path != link_path {
                if junction::create(&target_path, &link_path).is_ok() {
                    linked = true;
                }
            }
        }

        if !linked {
            fs::create_dir_all(&link_path)?;
        }
    }

    Ok(())
}

fn launch_profile_internal(
    cfg: &AppConfig,
    name: &str,
    project_override: Option<PathBuf>,
    managed_job: bool,
    proxy_url: Option<&str>,
) -> Result<RunningInstance, CoreError> {
    let profile: &ProfileConfig = cfg
        .profiles
        .iter()
        .find(|p| p.name == name)
        .ok_or_else(|| CoreError::ProfileNotFound(name.to_string()))?;

    let exe = resolve_antigravity_exe(profile.mode, cfg.exe_path.as_ref())?;
    let requested_project = project_override.unwrap_or_else(|| profile.default_project.clone());

    let mut state = load_state();
    let effective_project = resolve_project_workspace(
        &cfg.profiles_root,
        &profile.name,
        &requested_project,
        cfg.auto_git_worktree,
        &state,
    )?;

    let paths = prepare_profile_dirs(
        &cfg.profiles_root,
        &profile.name,
        cfg.isolate_extensions,
        &effective_project,
    )?;

    ensure_windows_user_dirs(&paths.home).map_err(|e| {
        CoreError::Process(format!(
            "Ошибка подготовки папок пользователя в {}: {e}",
            paths.home.display()
        ))
    })?;

    apply_titlebar_color(&paths.user_data, &profile.titlebar_color)?;

    let interceptor_exe = if cfg.intercept_oauth {
        std::env::current_exe().ok()
    } else {
        None
    };
    apply_external_browser_setting(&paths.user_data, interceptor_exe.as_deref())?;

    let mcp_exe = if cfg.enable_mcp_memory {
        std::env::current_exe().ok()
    } else {
        None
    };
    sync_mcp_memory_config(&paths.home, mcp_exe.as_deref())?;
    apply_profile_locale(&paths.user_data, cfg.enable_ru_patch)?;

    let mut cmd = Command::new(&exe);
    cmd.arg(format!("--user-data-dir={}", paths.user_data.display()));

    if profile.mode == LaunchMode::Ide {
        cmd.arg(format!("--extensions-dir={}", paths.extensions.display()))
            .arg(&effective_project);
    }

    if let Some(proxy) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) {
        cmd.arg(format!("--proxy-server={proxy}"))
            .arg("--proxy-bypass-list=localhost;127.0.0.1;[::1]")
            .arg("--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1")
            .env("HTTP_PROXY", proxy)
            .env("HTTPS_PROXY", proxy)
            .env("ALL_PROXY", proxy)
            .env("http_proxy", proxy)
            .env("https_proxy", proxy)
            .env("all_proxy", proxy)
            .env("NO_PROXY", "localhost,127.0.0.1,::1")
            .env("no_proxy", "localhost,127.0.0.1,::1");
    }

    cmd.env("ANTIPOD_PROFILE", &profile.name);
    cmd.current_dir(&effective_project);
    apply_isolation_env(&mut cmd, &paths.home, cfg.share_dev_toolchains);

    let child = cmd
        .spawn()
        .map_err(|e| CoreError::Process(format!("Ошибка запуска {}: {e}", exe.display())))?;
    let pid = child.id();

    let job = if managed_job {
        Some(make_managed_job(pid)?)
    } else {
        None
    };

    state.pids.insert(profile.name.clone(), pid);
    state.last_launched_profile = Some(profile.name.clone());
    if let Some(root) = git_repo_root(&requested_project) {
        state.active_repos.insert(profile.name.clone(), root);
    }
    let _ = save_state(&state);

    Ok(RunningInstance {
        profile_name: profile.name.clone(),
        pid,
        job,
    })
}

#[cfg(test)]
mod tests {
    use super::ensure_windows_user_dirs;
    use std::fs;

    #[test]
    fn creates_standard_user_dirs_inside_home() {
        let temp = std::env::temp_dir().join(format!(
            "antipod_test_home_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&temp);

        ensure_windows_user_dirs(&temp).expect("should create user dirs");

        for folder in ["Desktop", "Documents", "Downloads"] {
            assert!(
                fs::symlink_metadata(temp.join(folder)).is_ok(),
                "missing folder: {folder}"
            );
        }

        let _ = fs::remove_dir_all(&temp);
    }
}
