use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use directories::BaseDirs;
use serde::Serialize;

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
        for folder in [".crossmem", ".antigravity-features-v2"] {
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

#[derive(Debug, Clone, Default, Serialize)]
pub struct SystemImportStats {
    pub files_copied: usize,
    pub bytes_copied: u64,
    pub copied_user_data: bool,
    pub copied_gemini: bool,
    pub copied_extensions: bool,
}

fn copy_dir_filtered(
    src: &Path,
    dst: &Path,
    skip_dirs: &[&str],
    skip_files: &[&str],
    stats: &mut SystemImportStats,
) -> Result<(), CoreError> {
    if !src.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst)?;

    let entries = fs::read_dir(src)?;
    for entry in entries.flatten() {
        let name_os = entry.file_name();
        let name = name_os.to_string_lossy();
        let src_path = entry.path();
        let dst_path = dst.join(&name_os);

        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            if skip_dirs.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
                continue;
            }
            copy_dir_filtered(&src_path, &dst_path, skip_dirs, skip_files, stats)?;
        } else if file_type.is_file() {
            if skip_files.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
                continue;
            }
            if let Ok(bytes) = fs::copy(&src_path, &dst_path) {
                stats.files_copied += 1;
                stats.bytes_copied = stats.bytes_copied.saturating_add(bytes);
            }
        }
    }

    Ok(())
}

/// Копирует основной системный аккаунт Antigravity (%APPDATA%\Antigravity и ~/.gemini) в профиль AntiPod,
/// пропуская тяжёлые кэши и lock-файлы.
pub fn import_system_account(
    profiles_root: &Path,
    profile_name: &str,
    isolate_extensions: bool,
) -> Result<SystemImportStats, CoreError> {
    let base_dirs = BaseDirs::new()
        .ok_or_else(|| CoreError::Config("Не удалось определить системные папки пользователя".to_string()))?;

    let real_home = env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| base_dirs.home_dir().to_path_buf());

    let user_data_src = base_dirs.config_dir().join("Antigravity");
    let gemini_src = real_home.join(".gemini");
    let extensions_src = real_home.join(".antigravity").join("extensions");

    if !user_data_src.exists() && !gemini_src.exists() {
        return Err(CoreError::Config(
            "Системный аккаунт Antigravity не найден (%APPDATA%\\Antigravity и ~/.gemini отсутствуют)".to_string(),
        ));
    }

    let profile_root = profiles_root.join(profile_name);
    let user_data_dst = profile_root.join("user-data");
    let gemini_dst = profile_root.join("home").join(".gemini");
    let extensions_dst = if isolate_extensions {
        profile_root.join("extensions")
    } else {
        profiles_root.join("_shared-extensions")
    };

    let skip_user_data_dirs = [
        "Cache",
        "Code Cache",
        "GPUCache",
        "DawnCache",
        "DawnGraphiteCache",
        "DawnWebGPUCache",
        "CachedData",
        "GrShaderCache",
        "ShaderCache",
        "Crashpad",
        "logs",
    ];
    let skip_lock_files = [
        "SingletonLock",
        "SingletonSocket",
        "SingletonCookie",
        "lockfile",
    ];

    let mut stats = SystemImportStats::default();

    if user_data_src.exists() {
        copy_dir_filtered(
            &user_data_src,
            &user_data_dst,
            &skip_user_data_dirs,
            &skip_lock_files,
            &mut stats,
        )?;
        stats.copied_user_data = true;
    }

    if gemini_src.exists() {
        copy_dir_filtered(
            &gemini_src,
            &gemini_dst,
            &["tmp"],
            &skip_lock_files,
            &mut stats,
        )?;
        stats.copied_gemini = true;
    }

    if extensions_src.exists() {
        copy_dir_filtered(
            &extensions_src,
            &extensions_dst,
            &[],
            &skip_lock_files,
            &mut stats,
        )?;
        stats.copied_extensions = true;
    }

    Ok(stats)
}

pub fn profile_ssh_status(profiles_root: &Path, profile_name: &str) -> String {
    let ssh_dir = profiles_root
        .join(profile_name)
        .join("home")
        .join(".ssh");
    match fs::symlink_metadata(&ssh_dir) {
        Ok(meta) if meta.file_type().is_symlink() => "linked".to_string(),
        Ok(meta) if meta.is_dir() => {
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                // FILE_ATTRIBUTE_REPARSE_POINT = 0x400 (junction)
                if meta.file_attributes() & 0x400 != 0 {
                    return "linked".to_string();
                }
            }
            "local".to_string()
        }
        _ => "none".to_string(),
    }
}

fn find_host_ssh_dir() -> Option<PathBuf> {
    if let Ok(real_home) = env::var("USERPROFILE") {
        let p = PathBuf::from(real_home).join(".ssh");
        if p.exists() {
            return Some(p);
        }
    }
    if let Ok(username) = env::var("USERNAME") {
        let sys_drive = env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
        let p = PathBuf::from(format!("{sys_drive}\\Users\\{username}\\.ssh"));
        if p.exists() {
            return Some(p);
        }
    }
    None
}

pub fn connect_profile_ssh(
    profiles_root: &Path,
    profile_name: &str,
    mode: &str,
) -> Result<String, CoreError> {
    let host_ssh = find_host_ssh_dir().ok_or_else(|| {
        CoreError::Isolation("Папка .ssh не найдена в системном профиле пользователя".to_string())
    })?;
    let home_dir = profiles_root.join(profile_name).join("home");
    fs::create_dir_all(&home_dir)?;
    let dst_ssh = home_dir.join(".ssh");

    if fs::symlink_metadata(&dst_ssh).is_ok() {
        disconnect_profile_ssh(profiles_root, profile_name)?;
    }

    if mode == "copy" {
        let mut stats = SystemImportStats::default();
        copy_dir_filtered(&host_ssh, &dst_ssh, &[], &[], &mut stats)?;
        return Ok(format!(
            "Скопировано файлов SSH в профиль \"{profile_name}\": {}",
            stats.files_copied
        ));
    }

    #[cfg(windows)]
    {
        if junction::create(&host_ssh, &dst_ssh).is_ok() {
            return Ok(format!(
                "Подключён SSH-доступ (junction) к профилю \"{profile_name}\""
            ));
        }
    }

    let mut stats = SystemImportStats::default();
    copy_dir_filtered(&host_ssh, &dst_ssh, &[], &[], &mut stats)?;
    Ok(format!(
        "Скопированы ключи SSH в профиль \"{profile_name}\" ({} файлов)",
        stats.files_copied
    ))
}

pub fn disconnect_profile_ssh(profiles_root: &Path, profile_name: &str) -> Result<(), CoreError> {
    let dst_ssh = profiles_root
        .join(profile_name)
        .join("home")
        .join(".ssh");
    let Ok(meta) = fs::symlink_metadata(&dst_ssh) else {
        return Ok(());
    };
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_type().is_symlink() || (meta.file_attributes() & 0x400 != 0) {
            fs::remove_dir(&dst_ssh)?;
            return Ok(());
        }
    }
    if meta.is_dir() {
        fs::remove_dir_all(&dst_ssh)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_dir_filtered_skips_cache_and_locks() {
        let base = env::temp_dir().join(format!("antipod_import_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("dst");

        fs::create_dir_all(src.join("Cache")).expect("cache");
        fs::create_dir_all(src.join("User")).expect("user");
        fs::write(src.join("Cache").join("junk"), b"12345").expect("write junk");
        fs::write(src.join("SingletonLock"), b"lock").expect("write lock");
        fs::write(src.join("User").join("settings.json"), b"{}").expect("write settings");

        let mut stats = SystemImportStats::default();
        copy_dir_filtered(&src, &dst, &["Cache"], &["SingletonLock"], &mut stats).expect("copy");

        assert_eq!(stats.files_copied, 1);
        assert!(!dst.join("Cache").exists());
        assert!(!dst.join("SingletonLock").exists());
        assert!(dst.join("User").join("settings.json").exists());

        let _ = fs::remove_dir_all(&base);
    }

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
