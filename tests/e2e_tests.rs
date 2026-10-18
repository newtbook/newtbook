use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tempfile::tempdir;
use tower::ServiceExt;
use newtbook::config::{ConfigManager, NotebookConfig};
use newtbook::server::{app_router, AppState};

#[tokio::test]
async fn test_e2e_embedded_assets_and_vault_lifecycle() {
    let tmp = tempdir().unwrap();
    let config_dir = tmp.path().join("config");
    let vault_dir = tmp.path().join("MyObsidianVault");

    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::create_dir_all(&vault_dir).unwrap();

    // Setup Obsidian vault metadata and sample notes
    let obsidian_meta = vault_dir.join(".obsidian");
    std::fs::create_dir_all(&obsidian_meta).unwrap();
    std::fs::write(obsidian_meta.join("app.json"), r#"{"theme": "obsidian"}"#).unwrap();

    std::fs::write(
        vault_dir.join("Welcome.md"),
        "---\ntags: [welcome]\n---\n# Welcome to Newtbook\n\nCheck out [[Projects/Alpha]].\n",
    )
    .unwrap();

    let config_mgr = Arc::new(ConfigManager::new(Some(config_dir)).unwrap());
    let mut global_cfg = config_mgr.load_or_init().unwrap();

    let nb = NotebookConfig {
        id: "vault-1".to_string(),
        name: "My Obsidian Vault".to_string(),
        path: vault_dir.clone(),
        git: None,
    };
    global_cfg.notebooks.push(nb);

    let (tx, _rx) = broadcast::channel(100);
    let state = AppState {
        config_manager: config_mgr,
        global_config: Arc::new(RwLock::new(global_cfg)),
        event_hub: Arc::new(tx),
        mcp_sessions: newtbook::mcp::McpSessionManager::new(),
    };
    let app = app_router(state);

    // 1. Verify single binary serves embedded index.html on root /
    let req = Request::builder()
        .method("GET")
        .uri("/")
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let html = String::from_utf8_lossy(&body);
    assert!(html.contains("Newtbook"));
    assert!(html.contains("<script type=\"module\""));

    // 2. Verify vault tree lists notes while protecting .obsidian
    let req = Request::builder()
        .method("GET")
        .uri("/api/notebooks/vault-1/tree")
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let tree_json = String::from_utf8_lossy(&body);
    assert!(tree_json.contains("Welcome.md"));
    assert!(!tree_json.contains(".obsidian"));

    // Verify .obsidian still exists untouched on disk
    assert!(obsidian_meta.join("app.json").exists());
}
