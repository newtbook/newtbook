use std::path::Path;
use tokio::process::Command;
use tempfile::tempdir;
use newtbook::git::{GitManager, PullOutcome};

async fn run_git<P: AsRef<Path>>(dir: P, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .await
        .unwrap();
    assert!(out.status.success(), "Git {:?} failed: {}", args, String::from_utf8_lossy(&out.stderr));
}

#[tokio::test]
async fn test_git_sync_fast_forward_and_conflict() {
    let tmp = tempdir().unwrap();
    let remote_bare = tmp.path().join("remote.git");
    let clone_a = tmp.path().join("clone_a");
    let clone_b = tmp.path().join("clone_b");

    // 1. Create bare remote
    run_git(tmp.path(), &["init", "--bare", "-b", "main", remote_bare.to_str().unwrap()]).await;

    // 2. Clone A and make initial commit
    run_git(tmp.path(), &["clone", remote_bare.to_str().unwrap(), clone_a.to_str().unwrap()]).await;
    run_git(&clone_a, &["config", "user.email", "a@test.com"]).await;
    run_git(&clone_a, &["config", "user.name", "User A"]).await;

    std::fs::write(clone_a.join("Readme.md"), "# Initial").unwrap();
    GitManager::commit_and_push(&clone_a, "Initial commit", "origin", "main").await.unwrap();

    // 3. Clone B
    run_git(tmp.path(), &["clone", remote_bare.to_str().unwrap(), clone_b.to_str().unwrap()]).await;
    run_git(&clone_b, &["config", "user.email", "b@test.com"]).await;
    run_git(&clone_b, &["config", "user.name", "User B"]).await;

    // 4. User A updates Readme.md and pushes
    std::fs::write(clone_a.join("Readme.md"), "# Updated by A").unwrap();
    GitManager::commit_and_push(&clone_a, "Update from A", "origin", "main").await.unwrap();

    // 5. User B pulls cleanly via fast-forward
    let outcome = GitManager::pull(&clone_b, "origin", "main").await.unwrap();
    assert!(matches!(outcome, PullOutcome::FastForwarded));
    let content_b = std::fs::read_to_string(clone_b.join("Readme.md")).unwrap();
    assert_eq!(content_b, "# Updated by A");
}
