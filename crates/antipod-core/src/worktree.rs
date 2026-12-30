use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

use crate::config::RuntimeState;
use crate::CoreError;

#[derive(Debug, Clone, Serialize)]
pub struct WorktreeEntryInfo {
    pub path: String,
    pub branch: String,
    pub head: String,
    pub is_main: bool,
    pub dirty_files: usize,
    pub ahead_commits: usize,
}

fn git_cmd(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

pub fn resolve_project_workspace(
    profiles_root: &Path,
    profile_name: &str,
    requested_project: &Path,
    auto_worktree: bool,
    state: &RuntimeState,
) -> Result<PathBuf, CoreError> {
    if !auto_worktree {
        return Ok(requested_project.to_path_buf());
    }

    let Some(repo_root) = git_repo_root(requested_project) else {
        return Ok(requested_project.to_path_buf());
    };

    let occupied_by_other = state
        .active_repos
        .iter()
        .any(|(other, path)| other != profile_name && path == &repo_root);

    if !occupied_by_other {
        return Ok(requested_project.to_path_buf());
    }

    create_or_reuse_worktree(profiles_root, profile_name, &repo_root)
}

pub fn git_repo_root(dir: &Path) -> Option<PathBuf> {
    let output = git_cmd(dir)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if raw.is_empty() {
        None
    } else {
        Some(PathBuf::from(raw))
    }
}

fn create_or_reuse_worktree(
    profiles_root: &Path,
    profile_name: &str,
    repo_root: &Path,
) -> Result<PathBuf, CoreError> {
    let repo_name = repo_root
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("repo");

    let wt_parent = profiles_root.join(profile_name).join("worktrees");
    fs::create_dir_all(&wt_parent)?;
    let wt_path = wt_parent.join(repo_name);

    if wt_path.join(".git").exists() {
        return Ok(wt_path);
    }

    let branch = format!("antipod/{profile_name}");
    let status = git_cmd(repo_root)
        .args(["worktree", "add", "-B", &branch])
        .arg(&wt_path)
        .status()
        .map_err(|e| CoreError::Git(format!("Не удалось выполнить git worktree: {e}")))?;

    if !status.success() {
        return Err(CoreError::Git(format!(
            "git worktree add завершился с ошибкой для ветки {branch}"
        )));
    }

    Ok(wt_path)
}

fn count_dirty_files(dir: &Path) -> usize {
    let Ok(out) = git_cmd(dir)
        .args(["status", "--porcelain"])
        .output()
    else {
        return 0;
    };
    if !out.status.success() {
        return 0;
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .count()
}

fn count_ahead_commits(repo_root: &Path, branch: &str) -> usize {
    if branch.is_empty() || branch == "(detached)" {
        return 0;
    }
    let Ok(out) = git_cmd(repo_root)
        .args(["rev-list", "--count", &format!("HEAD..{branch}")])
        .output()
    else {
        return 0;
    };
    if !out.status.success() {
        return 0;
    }
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<usize>()
        .unwrap_or(0)
}

pub fn list_repo_worktrees(dir: &Path) -> Result<Vec<WorktreeEntryInfo>, CoreError> {
    let Some(repo_root) = git_repo_root(dir) else {
        return Ok(Vec::new());
    };
    let out = git_cmd(&repo_root)
        .args(["worktree", "list", "--porcelain"])
        .output()
        .map_err(|e| CoreError::Git(format!("Ошибка запуска git worktree list: {e}")))?;
    if !out.status.success() {
        return Err(CoreError::Git(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }

    let raw = String::from_utf8_lossy(&out.stdout);
    let mut result = Vec::new();
    let mut cur_path: Option<String> = None;
    let mut cur_head = String::new();
    let mut cur_branch = String::new();

    let flush_item = |out_vec: &mut Vec<WorktreeEntryInfo>,
                      p_opt: &mut Option<String>,
                      head: &mut String,
                      branch: &mut String,
                      idx_main: bool| {
        if let Some(p) = p_opt.take() {
            let dirty_files = count_dirty_files(Path::new(&p));
            let br_clean = branch.strip_prefix("refs/heads/").unwrap_or(branch).to_string();
            let ahead_commits = if idx_main {
                0
            } else {
                count_ahead_commits(&repo_root, &br_clean)
            };
            out_vec.push(WorktreeEntryInfo {
                path: p,
                branch: if br_clean.is_empty() {
                    "(detached)".to_string()
                } else {
                    br_clean
                },
                head: head.chars().take(8).collect(),
                is_main: idx_main,
                dirty_files,
                ahead_commits,
            });
            head.clear();
            branch.clear();
        }
    };

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            let is_main = result.is_empty();
            flush_item(&mut result, &mut cur_path, &mut cur_head, &mut cur_branch, is_main);
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("worktree ") {
            cur_path = Some(rest.trim().to_string());
        } else if let Some(rest) = trimmed.strip_prefix("HEAD ") {
            cur_head = rest.trim().to_string();
        } else if let Some(rest) = trimmed.strip_prefix("branch ") {
            cur_branch = rest.trim().to_string();
        }
    }
    let is_main = result.is_empty();
    flush_item(&mut result, &mut cur_path, &mut cur_head, &mut cur_branch, is_main);

    Ok(result)
}

pub fn merge_worktree_branch(
    repo_dir: &Path,
    branch: &str,
    remove_worktree: bool,
    worktree_path: Option<&Path>,
) -> Result<String, CoreError> {
    let repo_root = git_repo_root(repo_dir)
        .ok_or_else(|| CoreError::Git("Указанная папка не является Git-репозиторием".to_string()))?;
    let clean_branch = branch.trim();
    if clean_branch.is_empty() || clean_branch == "(detached)" {
        return Err(CoreError::Git("Не указана ветка worktree для слияния".to_string()));
    }
    if count_dirty_files(&repo_root) > 0 {
        return Err(CoreError::Git(
            "В основном репозитории есть незакоммиченные изменения. Сначала сделайте commit или stash.".to_string(),
        ));
    }

    if let Some(wt) = worktree_path {
        if wt.exists() && count_dirty_files(wt) > 0 {
            return Err(CoreError::Git(format!(
                "В worktree '{}' есть незакоммиченные изменения. Закоммитьте их перед Merge.",
                wt.display()
            )));
        }
    }

    let merge_msg = format!("Merge worktree branch '{clean_branch}' via AntiPod");
    let out = git_cmd(&repo_root)
        .args(["merge", "--no-ff", clean_branch, "-m", &merge_msg])
        .output()
        .map_err(|e| CoreError::Git(format!("Ошибка запуска git merge: {e}")))?;

    if !out.status.success() {
        let _ = git_cmd(&repo_root)
            .args(["merge", "--abort"])
            .output();
        let err_txt = String::from_utf8_lossy(&out.stderr).trim().to_string();
        let out_txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let msg = if err_txt.is_empty() { out_txt } else { err_txt };
        return Err(CoreError::Git(format!(
            "Конфликт или ошибка при Merge '{clean_branch}': {msg}"
        )));
    }

    let mut note = format!("Ветка '{clean_branch}' успешно влита в основную ветку.");
    if remove_worktree {
        if let Some(wt) = worktree_path {
            let rm_out = git_cmd(&repo_root)
                .args(["worktree", "remove"])
                .arg(wt)
                .output();
            if rm_out.is_ok_and(|o| o.status.success()) {
                let _ = git_cmd(&repo_root)
                    .args(["branch", "-d", clean_branch])
                    .output();
                note.push_str(" Worktree и ветка очищены.");
            }
        }
    }

    Ok(note)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_and_merge_git_worktree_roundtrip() {
        let base = std::env::temp_dir().join(format!("antipod_wt_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let repo = base.join("repo");
        fs::create_dir_all(&repo).expect("mkdir");

        let run = |dir: &Path, args: &[&str]| {
            let st = Command::new("git")
                .arg("-C")
                .arg(dir)
                .args(args)
                .status()
                .expect("git");
            assert!(st.success(), "git {:?} failed", args);
        };

        run(&repo, &["init"]);
        run(&repo, &["config", "user.email", "test@antipod.local"]);
        run(&repo, &["config", "user.name", "AntiPod Test"]);
        fs::write(repo.join("README.md"), "init\n").expect("write");
        run(&repo, &["add", "."]);
        run(&repo, &["commit", "-m", "initial"]);

        let wt_dir = base.join("wt_worker");
        run(&repo, &["worktree", "add", "-B", "antipod/worker", wt_dir.to_str().expect("str")]);
        fs::write(wt_dir.join("feature.txt"), "done\n").expect("write feature");
        run(&wt_dir, &["add", "."]);
        run(&wt_dir, &["commit", "-m", "add feature"]);

        let list = list_repo_worktrees(&repo).expect("list");
        assert_eq!(list.len(), 2);
        let worker = list.iter().find(|x| x.branch == "antipod/worker").expect("worker wt");
        assert_eq!(worker.ahead_commits, 1);

        let res = merge_worktree_branch(&repo, "antipod/worker", true, Some(&wt_dir)).expect("merge");
        assert!(res.contains("успешно влита"));
        assert!(repo.join("feature.txt").is_file());

        let _ = fs::remove_dir_all(&base);
    }
}
