use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::CoreError;

pub struct IsolatedPaths {
    pub home: PathBuf,
    pub user_data: PathBuf,
    pub extensions: PathBuf,
}

pub fn prepare_profile_dirs(
    profiles_root: &Path,
    profile_name: &str,
    isolate_extensions: bool,
    project_dir: &Path,
) -> Result<IsolatedPaths, CoreError> {
    let profile_root = profiles_root.join(profile_name);
    let home = profile_root.join("home");
    let user_data = profile_root.join("user-data");
    let extensions = if isolate_extensions {
        profile_root.join("extensions")
    } else {
        profiles_root.join("_shared-extensions")
    };

    fs::create_dir_all(&home)?;
    fs::create_dir_all(&user_data)?;
    fs::create_dir_all(&extensions)?;
    fs::create_dir_all(project_dir)?;

    ensure_junction(&home.join("Projects"), project_dir)?;

    if let Ok(real_home) = env::var("USERPROFILE") {
        let real_home_path = PathBuf::from(real_home);
        for folder in [".ssh", ".crossmem", ".antigravity-features-v2"] {
            let target = real_home_path.join(folder);
            ensure_junction(&home.join(folder), &target)?;
        }
    }

    Ok(IsolatedPaths {
        home,
        user_data,
        extensions,
    })
}

pub fn apply_isolation_env(cmd: &mut Command, profile_home: &Path, share_dev_toolchains: bool) {
    let (drive, home_path) = split_windows_drive(profile_home);

    cmd.env("USERPROFILE", profile_home)
        .env("HOME", profile_home)
        .env("HOMEDRIVE", drive)
        .env("HOMEPATH", home_path)
        .env("SSH_CONNECTION", "127.0.0.1 1234 127.0.0.1 22");

    if !share_dev_toolchains {
        return;
    }

    if let Ok(real_home_str) = env::var("USERPROFILE") {
        let real_home = PathBuf::from(real_home_str);

        let git_cfg = real_home.join(".gitconfig");
        if git_cfg.exists() && env::var_os("GIT_CONFIG_GLOBAL").is_none() {
            cmd.env("GIT_CONFIG_GLOBAL", git_cfg);
        }
        let cargo_home = real_home.join(".cargo");
        if cargo_home.exists() && env::var_os("CARGO_HOME").is_none() {
            cmd.env("CARGO_HOME", cargo_home);
        }
        let rustup_home = real_home.join(".rustup");
        if rustup_home.exists() && env::var_os("RUSTUP_HOME").is_none() {
            cmd.env("RUSTUP_HOME", rustup_home);
        }
    }
}

pub fn split_windows_drive(path: &Path) -> (String, String) {
    let s = path.to_string_lossy();
    if s.len() >= 2 && s.as_bytes()[1] == b':' {
        (s[..2].to_string(), s[2..].to_string())
    } else {
        ("C:".to_string(), s.to_string())
    }
}

#[cfg(windows)]
fn ensure_junction(link: &Path, target: &Path) -> Result<(), CoreError> {
    if target.exists() && !link.exists() {
        junction::create(target, link).map_err(|e| {
            CoreError::Isolation(format!(
                "Не удалось создать NTFS junction {}: {e}",
                link.display()
            ))
        })?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn ensure_junction(_link: &Path, _target: &Path) -> Result<(), CoreError> {
    Ok(())
}

fn dir_size_bytes(path: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(path) else {
        return 0;
    };
    let mut total = 0u64;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            total = total.saturating_add(dir_size_bytes(&p));
        } else if let Ok(meta) = entry.metadata() {
            total = total.saturating_add(meta.len());
        }
    }
    total
}

/// Удаляет временные кэши Chromium/Electron в профиле без потери куки, токенов и настроек.
pub fn clear_profile_cache(profiles_root: &Path, profile_name: &str) -> Result<u64, CoreError> {
    let profile_root = profiles_root.join(profile_name);
    let user_data = profile_root.join("user-data");
    let chrome_default = profile_root.join("chrome-data").join("Default");

    let user_data_caches = [
        "Cache",
        "Code Cache",
        "GPUCache",
        "DawnCache",
        "DawnGraphiteCache",
        "DawnWebGPUCache",
        "CachedData",
        "logs",
        "Crashpad",
    ];
    let chrome_caches = ["Cache", "Code Cache", "GPUCache"];

    let mut freed = 0u64;
    for sub in user_data_caches {
        let target = user_data.join(sub);
        if target.exists() {
            freed = freed.saturating_add(dir_size_bytes(&target));
            let _ = fs::remove_dir_all(&target);
        }
    }
    for sub in chrome_caches {
        let target = chrome_default.join(sub);
        if target.exists() {
            freed = freed.saturating_add(dir_size_bytes(&target));
            let _ = fs::remove_dir_all(&target);
        }
    }

    Ok(freed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clears_only_cache_dirs() {
        let base = env::temp_dir().join(format!("antipod_cache_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let user_data = base.join("acc1").join("user-data");
        fs::create_dir_all(user_data.join("Cache")).expect("cache dir");
        fs::create_dir_all(user_data.join("User")).expect("user dir");
        fs::write(user_data.join("Cache").join("blob"), vec![1u8; 2048]).expect("write cache");
        fs::write(user_data.join("User").join("settings.json"), "{}").expect("write settings");

        let freed = clear_profile_cache(&base, "acc1").expect("clear cache");
        assert!(freed >= 2048);
        assert!(!user_data.join("Cache").exists());
        assert!(user_data.join("User").join("settings.json").exists());

        let _ = fs::remove_dir_all(&base);
    }
}
