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
async fn test_api_note_crud_flow() {
    let tmp = tempdir().unwrap();
    let config_dir = tmp.path().join("config");
    let vault_dir = tmp.path().join("vault");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::create_dir_all(&vault_dir).unwrap();

    let config_mgr = Arc::new(ConfigManager::new(Some(config_dir)).unwrap());
    let mut global_cfg = config_mgr.load_or_init().unwrap();

    let nb = NotebookConfig {
        id: "test-nb".to_string(),
        name: "Test Notebook".to_string(),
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

    // 1. Create/Write note
    let note_content = "---\ntitle: API Note\n---\n# Hello from API\n";
    let req = Request::builder()
        .method("PUT")
        .uri("/api/notebooks/test-nb/notes/Folder/Note1.md")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "content": note_content
        })).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // 2. Read note
    let req = Request::builder()
        .method("GET")
        .uri("/api/notebooks/test-nb/notes/Folder/Note1.md")
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let detail: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(detail["path"], "Folder/Note1.md");
    assert_eq!(detail["content"], note_content);
    assert!(detail["frontmatter_yaml"].as_str().unwrap().contains("title: API Note"));

    // 3. Rename note
    let req = Request::builder()
        .method("POST")
        .uri("/api/notebooks/test-nb/rename")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "old_path": "Folder/Note1.md",
            "new_path": "Folder/Renamed.md"
        })).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    // 4. Delete note
    let req = Request::builder()
        .method("DELETE")
        .uri("/api/notebooks/test-nb/notes/Folder/Renamed.md")
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);

    // 5. Verify deleted note is 404
    let req = Request::builder()
        .method("GET")
        .uri("/api/notebooks/test-nb/notes/Folder/Renamed.md")
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_api_settings_get_and_patch_flow() {
    let tmp = tempdir().unwrap();
    let config_dir = tmp.path().join("config");
    let vault_dir = tmp.path().join("vault");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::create_dir_all(&vault_dir).unwrap();

    let config_mgr = Arc::new(ConfigManager::new(Some(config_dir.clone())).unwrap());
    let mut global_cfg = config_mgr.load_or_init().unwrap();

    let nb = NotebookConfig {
        id: "test-nb".to_string(),
        name: "Test Notebook".to_string(),
        path: vault_dir.clone(),
        git: None,
    };
    global_cfg.notebooks.push(nb);

    let (tx, mut rx) = broadcast::channel(100);
    let state = AppState {
        config_manager: config_mgr,
        global_config: Arc::new(RwLock::new(global_cfg)),
        event_hub: Arc::new(tx),
        mcp_sessions: newtbook::mcp::McpSessionManager::new(),
    };
    let app = app_router(state);

    // 1. GET /api/settings?notebook_id=test-nb
    let req = Request::builder()
        .method("GET")
        .uri("/api/settings?notebook_id=test-nb")
        .body(Body::empty())
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(json["schemas"].as_array().unwrap().len() >= 6);
    assert_eq!(json["evaluated"]["core"]["editor_font_size"], 14);

    // 2. PATCH /api/settings - Global update
    let req = Request::builder()
        .method("PATCH")
        .uri("/api/settings")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "target_scope": "global",
            "namespace": "core",
            "key": "editor_font_size",
            "value": 18
        })).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(json["evaluated_value"], 18);

    // Verify WebSocket event was broadcast
    let ws_event = rx.recv().await.unwrap();
    assert_eq!(ws_event.kind, "setting_changed");
    assert_eq!(ws_event.namespace, Some("core".to_string()));
    assert_eq!(ws_event.key, Some("editor_font_size".to_string()));
    assert_eq!(ws_event.evaluated_value, Some(serde_json::json!(18)));

    // Verify disk persistence in global config
    let saved_global = std::fs::read_to_string(config_dir.join("config.yaml")).unwrap();
    assert!(saved_global.contains("editor_font_size"));

    // 3. PATCH /api/settings - Notebook override
    let req = Request::builder()
        .method("PATCH")
        .uri("/api/settings")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "target_scope": "notebook",
            "notebook_id": "test-nb",
            "namespace": "core",
            "key": "editor_font_size",
            "value": 24
        })).unwrap()))
        .unwrap();

    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(json["evaluated_value"], 24);

    // Verify disk persistence in notebook config
    let saved_vault = std::fs::read_to_string(vault_dir.join(".newtbook").join("config.yaml")).unwrap();
    assert!(saved_vault.contains("editor_font_size"));

    // 4. GET /api/settings?notebook_id=test-nb now returns 24 as evaluated
    let req = Request::builder()
        .method("GET")
        .uri("/api/settings?notebook_id=test-nb")
        .body(Body::empty())
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(json["evaluated"]["core"]["editor_font_size"], 24);
    assert_eq!(json["global_settings"]["core"]["editor_font_size"], 18);
    assert_eq!(json["notebook_overrides"]["core"]["editor_font_size"], 24);

    // 5. Validation failure: vim_mode is global_only, cannot be set on notebook
    let req = Request::builder()
        .method("PATCH")
        .uri("/api/settings")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "target_scope": "notebook",
            "notebook_id": "test-nb",
            "namespace": "core",
            "key": "vim_mode",
            "value": true
        })).unwrap()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    // 6. Reset override to global ("Reset to Global")
    let req = Request::builder()
        .method("PATCH")
        .uri("/api/settings")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "target_scope": "notebook",
            "notebook_id": "test-nb",
            "namespace": "core",
            "key": "editor_font_size",
            "value": null
        })).unwrap()))
        .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(json["evaluated_value"], 18); // Reverted back to global!
}

#[tokio::test]
async fn test_api_plugin_log_endpoint() {
    let tmp = tempdir().unwrap();
    let config_dir = tmp.path().join("config");
    let vault_dir = tmp.path().join("vault");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::create_dir_all(&vault_dir).unwrap();

    let config_mgr = Arc::new(ConfigManager::new(Some(config_dir)).unwrap());
    let global_cfg = config_mgr.load_or_init().unwrap();

    let (tx, _rx) = broadcast::channel(100);
    let state = AppState {
        config_manager: config_mgr,
        global_config: Arc::new(RwLock::new(global_cfg)),
        event_hub: Arc::new(tx),
        mcp_sessions: newtbook::mcp::McpSessionManager::new(),
    };
    let app = app_router(state);

    let req = Request::builder()
        .method("POST")
        .uri("/api/plugins/my-plugin/logs")
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "level": "error",
            "action_id": "share-action",
            "note_path": "Test.md",
            "message": "Failed to connect to external service",
            "stack": "Error: network error\n  at run (client.js:10)"
        })).unwrap()))
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_api_get_vault_tags() {
    let tmp = tempdir().unwrap();
    let config_dir = tmp.path().join("config");
    let vault_dir = tmp.path().join("vault");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::create_dir_all(&vault_dir).unwrap();

    // Create notes with tags
    let note1 = "---\ntitle: Note One\ntags:\n  - rust\n  - api\n---\nSome body with #guide.";
    let note2 = "---\ntitle: Note Two\n---\nOnly body tag here: #rust.";
    std::fs::write(vault_dir.join("Note1.md"), note1).unwrap();
    std::fs::write(vault_dir.join("Note2.md"), note2).unwrap();

    let config_mgr = Arc::new(ConfigManager::new(Some(config_dir)).unwrap());
    let mut global_cfg = config_mgr.load_or_init().unwrap();

    let nb = NotebookConfig {
        id: "test-nb".to_string(),
        name: "Test Notebook".to_string(),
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
        .uri("/api/notebooks/test-nb/tags")
        .body(Body::empty())
        .unwrap();

    let res = app.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let body_bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
    assert!(json.is_array());
    let tags = json.as_array().unwrap();

    let tag_names: Vec<&str> = tags.iter().map(|t| t["tag"].as_str().unwrap()).collect();
    assert_eq!(tag_names, vec!["api", "guide", "rust"]);

    let rust_tag = tags.iter().find(|t| t["tag"] == "rust").unwrap();
    assert_eq!(rust_tag["count"], 2);
    assert_eq!(rust_tag["notes"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn test_api_mcp_sse_handshake_and_tool_call() {
    let tmp = tempdir().unwrap();
    let config_dir = tmp.path().join("config");
    let vault_dir = tmp.path().join("vault");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::create_dir_all(&vault_dir).unwrap();

    let note1 = "---\ntitle: Welcome Note\ntags:\n  - intro\n  - help\n---\n# Welcome to MCP";
    let note2 = "---\ntitle: Help Guide\ntags:\n  - help\n---\n# Help Guide";
    std::fs::write(vault_dir.join("Welcome.md"), note1).unwrap();
    std::fs::write(vault_dir.join("Help.md"), note2).unwrap();

    let config_mgr = Arc::new(ConfigManager::new(Some(config_dir)).unwrap());
    let mut global_cfg = config_mgr.load_or_init().unwrap();

    let nb = NotebookConfig {
        id: "mcp-nb".to_string(),
        name: "MCP Test Notebook".to_string(),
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

    // 1. Initiate GET /mcp
    let sse_req = Request::builder()
        .method("GET")
        .uri("/mcp")
        .body(Body::empty())
        .unwrap();

    let sse_res = app.clone().oneshot(sse_req).await.unwrap();
    assert_eq!(sse_res.status(), StatusCode::OK);
    let content_type = sse_res.headers().get("content-type").unwrap().to_str().unwrap();
    assert!(content_type.contains("text/event-stream"));

    let mut body = sse_res.into_body();

    // Read initial endpoint event
    let frame = body.frame().await.unwrap().unwrap();
    let data = frame.into_data().unwrap();
    let text = String::from_utf8(data.to_vec()).unwrap();
    assert!(text.contains("event: endpoint"));
    assert!(text.contains("/mcp/message?sessionId="));

    // Extract endpoint URI
    let endpoint = text
        .lines()
        .find(|l| l.starts_with("data: "))
        .map(|l| l.trim_start_matches("data: ").trim())
        .unwrap()
        .to_string();

    // 2. Post initialize
    let init_req = Request::builder()
        .method("POST")
        .uri(&endpoint)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        })).unwrap()))
        .unwrap();

    let init_res = app.clone().oneshot(init_req).await.unwrap();
    assert_eq!(init_res.status(), StatusCode::ACCEPTED);

    // Read response from SSE stream
    let frame = body.frame().await.unwrap().unwrap();
    let init_data = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(init_data.contains("event: message"));
    assert!(init_data.contains("\"protocolVersion\":\"2024-11-05\""));
    assert!(init_data.contains("\"name\":\"newtbook\""));

    // 3. Post tools/list
    let list_req = Request::builder()
        .method("POST")
        .uri(&endpoint)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list",
            "params": {}
        })).unwrap()))
        .unwrap();

    let list_res = app.clone().oneshot(list_req).await.unwrap();
    assert_eq!(list_res.status(), StatusCode::ACCEPTED);

    let frame = body.frame().await.unwrap().unwrap();
    let list_data = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(list_data.contains("\"list_notebooks\""));
    assert!(list_data.contains("\"list_notes\""));
    assert!(list_data.contains("\"read_note\""));
    assert!(list_data.contains("\"write_note\""));
    assert!(list_data.contains("\"list_tags\""));
    assert!(list_data.contains("\"filter_notes_by_tags\""));

    // 4. Post tools/call for filter_notes_by_tags
    let call_req = Request::builder()
        .method("POST")
        .uri(&endpoint)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_string(&serde_json::json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "filter_notes_by_tags",
                "arguments": {
                    "tags": ["help", "intro"]
                }
            }
        })).unwrap()))
        .unwrap();

    let call_res = app.clone().oneshot(call_req).await.unwrap();
    assert_eq!(call_res.status(), StatusCode::ACCEPTED);

    let frame = body.frame().await.unwrap().unwrap();
    let call_data = String::from_utf8(frame.into_data().unwrap().to_vec()).unwrap();
    assert!(call_data.contains("Welcome.md"));
    assert!(!call_data.contains("Help.md")); // Help.md does not have 'intro' tag
}

