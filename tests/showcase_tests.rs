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
use newtbook::plugin::PluginManager;
use newtbook::server::{app_router, AppState};

#[tokio::test]
async fn test_plugin_showcase_page_synchronization_and_api() {
    let tmp = tempdir().unwrap();
    let config_dir = tmp.path().join("config");
    let plugins_dir = config_dir.join("plugins");
    let vault_dir = tmp.path().join("Showcase");

    std::fs::create_dir_all(&plugins_dir).unwrap();
    std::fs::create_dir_all(&vault_dir).unwrap();

    // 1. Create a mock plugin with a showcase note
    let plugin_dir = plugins_dir.join("test-plugin");
    let plugin_showcase_dir = plugin_dir.join("showcase");
    std::fs::create_dir_all(&plugin_showcase_dir).unwrap();

    let manifest = r#"{
        "id": "test-plugin",
        "name": "Test Plugin",
        "version": "1.0.0",
        "client_entry": "client.js"
    }"#;
    std::fs::write(plugin_dir.join("manifest.json"), manifest).unwrap();
    std::fs::write(
        plugin_showcase_dir.join("Plugin Demo.md"),
        "# Plugin Demo\n\nContributed by test-plugin!\n",
    )
    .unwrap();

    // 2. Verify PluginManager syncs the showcase note
    let plugin_mgr = PluginManager::new(plugins_dir.clone());
    plugin_mgr.sync_plugin_showcase_pages(&vault_dir);

    let synced_note = vault_dir.join("Plugins").join("Plugin Demo.md");
    assert!(synced_note.exists(), "Plugin showcase page must be synced into vault/Plugins/");

    // 3. Verify server file tree API includes the synced showcase note
    let config_mgr = Arc::new(ConfigManager::new(Some(config_dir)).unwrap());
    let mut global_cfg = config_mgr.load_or_init().unwrap();
    let nb = NotebookConfig {
        id: "showcase".to_string(),
        name: "Newtbook Showcase".to_string(),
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

    let req = Request::builder()
        .method("GET")
        .uri("/api/notebooks/showcase/tree")
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body = res.into_body().collect().await.unwrap().to_bytes();
    let tree: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let tree_str = tree.to_string();
    assert!(tree_str.contains("Plugin Demo.md"), "Tree must contain plugin-contributed note");

    // 4. Verify plugin settings are discovered and returned in /api/settings
    let plugin_with_settings = plugins_dir.join("yt-test");
    std::fs::create_dir_all(&plugin_with_settings).unwrap();
    let yt_manifest = r#"{
        "id": "yt-test",
        "name": "YT Test",
        "version": "1.0.0",
        "settings": [
            {
                "key": "default_width",
                "label": "Width",
                "description": "Player width",
                "type": "number",
                "scope": "global_with_override",
                "default": 720
            }
        ]
    }"#;
    std::fs::write(plugin_with_settings.join("manifest.json"), yt_manifest).unwrap();

    let req = Request::builder()
        .method("GET")
        .uri("/api/settings?notebook_id=showcase")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = res.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["evaluated"]["yt-test"]["default_width"], 720);
}
