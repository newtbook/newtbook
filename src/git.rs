use std::path::Path;
use serde::{Deserialize, Serialize};
use tokio::process::Command;
use anyhow::{anyhow, Context, Result};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GitStatusSummary {
    pub enabled: bool,
    pub branch: String,
    pub is_dirty: bool,
    pub modified: Vec<String>,
    pub untracked: Vec<String>,
    pub has_conflicts: bool,
    pub conflicted_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PullOutcome {
    UpToDate,
    FastForwarded,
    Conflict(Vec<String>),
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictDetail {
    pub path: String,
    pub ours: String,
    pub theirs: String,
    pub current: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommitRequest {
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveConflictRequest {
    pub path: String,
    pub merged_content: String,
}

pub struct GitManager;

impl GitManager {
    pub fn is_git_repo<P: AsRef<Path>>(vault_path: P) -> bool {
        vault_path.as_ref().join(".git").exists()
    }

    pub async fn get_status<P: AsRef<Path>>(vault_path: P) -> Result<GitStatusSummary> {
        let p = vault_path.as_ref();
        if !Self::is_git_repo(p) {
            return Ok(GitStatusSummary {
                enabled: false,
                branch: "".to_string(),
                is_dirty: false,
                modified: Vec::new(),
                untracked: Vec::new(),
                has_conflicts: false,
                conflicted_files: Vec::new(),
            });
        }

        let output = Command::new("git")
            .arg("status")
            .arg("--porcelain=v1")
            .arg("-b")
            .current_dir(p)
            .output()
            .await
            .context("Failed to execute git status")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut branch = "main".to_string();
        let mut modified = Vec::new();
        let mut untracked = Vec::new();
        let mut conflicted = Vec::new();

        for line in stdout.lines() {
            if line.starts_with("## ") {
                let header = &line[3..];
                if let Some(b) = header.split("...").next() {
                    branch = b.trim().to_string();
                }
                continue;
            }

            if line.len() < 3 {
                continue;
            }

            let code = &line[0..2];
            let filename = line[3..].trim().to_string();

            if code == "UU" || code == "AA" || code == "UD" || code == "DU" {
                conflicted.push(filename);
            } else if code == "??" {
                untracked.push(filename);
            } else {
                modified.push(filename);
            }
        }

        let is_dirty = !modified.is_empty() || !untracked.is_empty() || !conflicted.is_empty();
        let has_conflicts = !conflicted.is_empty();

        Ok(GitStatusSummary {
            enabled: true,
            branch,
            is_dirty,
            modified,
            untracked,
            has_conflicts,
            conflicted_files: conflicted,
        })
    }

    pub async fn pull<P: AsRef<Path>>(
        vault_path: P,
        remote: &str,
        branch: &str,
    ) -> Result<PullOutcome> {
        let p = vault_path.as_ref();
        if !Self::is_git_repo(p) {
            return Ok(PullOutcome::Error("Not a git repository".to_string()));
        }

        // 1. Fetch remote
        let fetch_res = Command::new("git")
            .args(["fetch", remote, branch])
            .current_dir(p)
            .output()
            .await;

        if let Err(e) = fetch_res {
            return Ok(PullOutcome::Error(format!("Failed to fetch: {}", e)));
        }

        // 2. Try fast-forward merge
        let ff_res = Command::new("git")
            .args(["merge", "--ff-only", &format!("{}/{}", remote, branch)])
            .current_dir(p)
            .output()
            .await?;

        if ff_res.status.success() {
            let out = String::from_utf8_lossy(&ff_res.stdout);
            if out.contains("Already up to date") {
                return Ok(PullOutcome::UpToDate);
            } else {
                return Ok(PullOutcome::FastForwarded);
            }
        }

        // Check if there are conflicts
        let status = Self::get_status(p).await?;
        if status.has_conflicts {
            return Ok(PullOutcome::Conflict(status.conflicted_files));
        }

        Ok(PullOutcome::Error(String::from_utf8_lossy(&ff_res.stderr).to_string()))
    }

    pub async fn commit_and_push<P: AsRef<Path>>(
        vault_path: P,
        message: &str,
        remote: &str,
        branch: &str,
    ) -> Result<()> {
        let p = vault_path.as_ref();

        // Stage all files
        let add_out = Command::new("git")
            .args(["add", "-A"])
            .current_dir(p)
            .output()
            .await?;
        if !add_out.status.success() {
            return Err(anyhow!("git add failed: {}", String::from_utf8_lossy(&add_out.stderr)));
        }

        // Commit
        let commit_out = Command::new("git")
            .args(["commit", "-m", message])
            .current_dir(p)
            .output()
            .await?;
        if !commit_out.status.success() {
            let stderr = String::from_utf8_lossy(&commit_out.stderr);
            let stdout = String::from_utf8_lossy(&commit_out.stdout);
            if !stdout.contains("nothing to commit") {
                return Err(anyhow!("git commit failed: {} {}", stdout, stderr));
            }
        }

        // Push
        let push_out = Command::new("git")
            .args(["push", remote, branch])
            .current_dir(p)
            .output()
            .await?;
        if !push_out.status.success() {
            return Err(anyhow!("git push failed: {}", String::from_utf8_lossy(&push_out.stderr)));
        }

        Ok(())
    }

    pub async fn get_conflict_detail<P: AsRef<Path>>(
        vault_path: P,
        rel_path: &str,
    ) -> Result<ConflictDetail> {
        let p = vault_path.as_ref();

        let ours_out = Command::new("git")
            .args(["show", &format!(":2:{}", rel_path)])
            .current_dir(p)
            .output()
            .await?;
        let ours = String::from_utf8_lossy(&ours_out.stdout).to_string();

        let theirs_out = Command::new("git")
            .args(["show", &format!(":3:{}", rel_path)])
            .current_dir(p)
            .output()
            .await?;
        let theirs = String::from_utf8_lossy(&theirs_out.stdout).to_string();

        let current_path = p.join(rel_path);
        let current = if current_path.exists() {
            std::fs::read_to_string(&current_path).unwrap_or_default()
        } else {
            String::new()
        };

        Ok(ConflictDetail {
            path: rel_path.to_string(),
            ours,
            theirs,
            current,
        })
    }

    pub async fn resolve_conflict<P: AsRef<Path>>(
        vault_path: P,
        rel_path: &str,
        merged_content: &str,
        remote: &str,
        branch: &str,
    ) -> Result<()> {
        let p = vault_path.as_ref();
        let target = p.join(rel_path);
        std::fs::write(&target, merged_content)?;

        Command::new("git")
            .args(["add", rel_path])
            .current_dir(p)
            .output()
            .await?;

        let commit_msg = format!("Merge conflict resolved in {}", rel_path);
        Command::new("git")
            .args(["commit", "-m", &commit_msg])
            .current_dir(p)
            .output()
            .await?;

        // Attempt push after resolving
        let _ = Command::new("git")
            .args(["push", remote, branch])
            .current_dir(p)
            .output()
            .await;

        Ok(())
    }

    pub fn start_background_pull_worker(
        vault_path: std::path::PathBuf,
        remote: String,
        branch: String,
        interval_secs: u64,
        event_hub: crate::watcher::EventHub,
        notebook_id: String,
    ) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(interval_secs));
            loop {
                interval.tick().await;
                if Self::is_git_repo(&vault_path) {
                    if let Ok(outcome) = Self::pull(&vault_path, &remote, &branch).await {
                        if matches!(outcome, PullOutcome::FastForwarded) {
                            let _ = event_hub.send(crate::watcher::VaultChangeEvent::file_event(
                                notebook_id.clone(),
                                "pull_fast_forward",
                                "",
                            ));
                        }
                    }
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_git_status_detection() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();

        // 1. Not a git repo
        let status = GitManager::get_status(root).await.unwrap();
        assert!(!status.enabled);

        // 2. Initialize git repo
        Command::new("git")
            .args(["init", "-b", "main"])
            .current_dir(root)
            .output()
            .await
            .unwrap();

        Command::new("git")
            .args(["config", "user.email", "test@newtbook.local"])
            .current_dir(root)
            .output()
            .await
            .unwrap();
        Command::new("git")
            .args(["config", "user.name", "Newtbook Test"])
            .current_dir(root)
            .output()
            .await
            .unwrap();

        let status = GitManager::get_status(root).await.unwrap();
        assert!(status.enabled);
        assert!(!status.is_dirty);

        // 3. Add an untracked file
        std::fs::write(root.join("Note.md"), "hello").unwrap();
        let status = GitManager::get_status(root).await.unwrap();
        assert!(status.is_dirty);
        assert_eq!(status.untracked.len(), 1);
        assert_eq!(status.untracked[0], "Note.md");
    }
}
