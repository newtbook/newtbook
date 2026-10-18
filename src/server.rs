use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    http::StatusCode,
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse,
    },
    routing::{get, post},
    Json, Router,
};
use futures_util::stream::{self, Stream, StreamExt};
use serde::{Deserialize, Serialize};
use crate::config::{ConfigManager, GlobalConfig, NotebookConfig, ResolvedNotebook};
use crate::git::{CommitRequest, ConflictDetail, GitManager, GitStatusSummary, PullOutcome, ResolveConflictRequest};
use crate::note::{delete_note, read_note, rename_note, write_note, NoteDetail, NotePayload, RenamePayload};
use crate::vault::build_file_tree;
use crate::watcher::{EventHub, VaultChangeEvent};

#[derive(Clone)]
pub struct AppState {
    pub config_manager: Arc<ConfigManager>,
    pub global_config: Arc<RwLock<GlobalConfig>>,
    pub event_hub: EventHub,
    pub mcp_sessions: crate::mcp::McpSessionManager,
}

#[derive(Serialize)]
pub struct ApiError {
    pub error: String,
}

impl ApiError {
    pub fn new(msg: impl Into<String>) -> Self {
        Self { error: msg.into() }
    }
}

pub fn app_router(state: AppState) -> Router {
    Router::new()
        .route("/mcp", get(mcp_sse_handler))
        .route("/mcp/message", post(mcp_message_handler))
        .route("/api/notebooks", get(list_notebooks).post(add_notebook))
        .route("/api/notebooks/:id/tree", get(get_vault_tree))
        .route("/api/notebooks/:id/tags", get(get_vault_tags))
        .route("/api/notebooks/:id/notes/*path", get(get_note).put(put_note).delete(remove_note))
        .route("/api/notebooks/:id/rename", post(rename_item))
        .route("/api/notebooks/:id/git/status", get(get_git_status))
        .route("/api/notebooks/:id/git/commit", post(git_commit_push))
        .route("/api/notebooks/:id/git/pull", post(git_pull))
        .route("/api/notebooks/:id/git/conflict", get(get_git_conflict).post(git_resolve_conflict))
        .route("/api/settings", get(get_settings).patch(update_setting))
        .route("/api/plugins", get(list_plugins))
        .route("/api/plugins/:id/client.js", get(get_plugin_client_script))
        .route("/api/plugins/:id/logs", post(log_plugin_event))
        .route("/ws", get(ws_handler))
        .fallback(crate::assets::static_handler)
        .with_state(state)
}

async fn find_notebook(state: &AppState, id: &str) -> Result<ResolvedNotebook, (StatusCode, Json<ApiError>)> {
    let cfg = state.global_config.read().await;
    let nb = cfg.notebooks.iter().find(|n| n.id == id).cloned();
    match nb {
        Some(nb) => Ok(state.config_manager.resolve_notebook(&nb)),
        None => Err((
            StatusCode::NOT_FOUND,
            Json(ApiError::new(format!("Notebook '{}' not found", id))),
        )),
    }
}

pub async fn list_notebooks(
    State(state): State<AppState>,
) -> Result<Json<Vec<ResolvedNotebook>>, (StatusCode, Json<ApiError>)> {
    let cfg = state.global_config.read().await;
    let resolved = cfg
        .notebooks
        .iter()
        .map(|nb| state.config_manager.resolve_notebook(nb))
        .collect();
    Ok(Json(resolved))
}

#[derive(Deserialize)]
pub struct AddNotebookRequest {
    pub name: String,
    pub path: String,
    pub id: Option<String>,
}

pub async fn add_notebook(
    State(state): State<AppState>,
    Json(payload): Json<AddNotebookRequest>,
) -> Result<Json<ResolvedNotebook>, (StatusCode, Json<ApiError>)> {
    let id = payload.id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let path = std::path::PathBuf::from(payload.path);

    if !path.exists() {
        if let Err(e) = std::fs::create_dir_all(&path) {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ApiError::new(format!("Failed to create notebook directory: {}", e))),
            ));
        }
    }

    let nb = NotebookConfig {
        id: id.clone(),
        name: payload.name,
        path,
        git: None,
    };

    {
        let mut cfg = state.global_config.write().await;
        cfg.notebooks.push(nb.clone());
        let yaml = serde_yaml::to_string(&*cfg).map_err(|e| {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiError::new(e.to_string())))
        })?;
        if let Err(e) = std::fs::write(state.config_manager.config_path(), yaml) {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError::new(format!("Failed to persist config: {}", e))),
            ));
        }
    }

    let resolved = state.config_manager.resolve_notebook(&nb);
    Ok(Json(resolved))
}

pub async fn get_vault_tree(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    let plugin_mgr = crate::plugin::PluginManager::new(state.config_manager.plugins_dir());
    plugin_mgr.sync_plugin_showcase_pages(&nb.path);
    let tree = build_file_tree(&nb.path).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError::new(e.to_string())),
        )
    })?;
    Ok(Json(tree))
}

pub async fn get_vault_tags(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    let tags = crate::vault::build_tag_index(&nb.path).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError::new(e.to_string())),
        )
    })?;
    Ok(Json(tags))
}

pub async fn get_note(
    State(state): State<AppState>,
    Path((id, path)): Path<(String, String)>,
) -> Result<Json<NoteDetail>, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    let note = read_note(&nb.path, &path).map_err(|e| match e {
        crate::vault::VaultError::NotFound(p) => (
            StatusCode::NOT_FOUND,
            Json(ApiError::new(format!("Note not found: {}", p))),
        ),
        _ => (
            StatusCode::BAD_REQUEST,
            Json(ApiError::new(e.to_string())),
        ),
    })?;
    Ok(Json(note))
}

pub async fn put_note(
    State(state): State<AppState>,
    Path((id, path)): Path<(String, String)>,
    Json(payload): Json<NotePayload>,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    write_note(&nb.path, &path, &payload.content).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError::new(e.to_string())),
        )
    })?;
    let _ = state.event_hub.send(VaultChangeEvent::file_event(id, "modify", path));
    Ok(StatusCode::OK)
}

pub async fn remove_note(
    State(state): State<AppState>,
    Path((id, path)): Path<(String, String)>,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    delete_note(&nb.path, &path).map_err(|e| match e {
        crate::vault::VaultError::NotFound(p) => (
            StatusCode::NOT_FOUND,
            Json(ApiError::new(format!("Not found: {}", p))),
        ),
        _ => (
            StatusCode::BAD_REQUEST,
            Json(ApiError::new(e.to_string())),
        ),
    })?;
    let _ = state.event_hub.send(VaultChangeEvent::file_event(id, "remove", path));
    Ok(StatusCode::NO_CONTENT)
}

pub async fn rename_item(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<RenamePayload>,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    rename_note(&nb.path, &payload.old_path, &payload.new_path).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError::new(e.to_string())),
        )
    })?;
    let _ = state.event_hub.send(VaultChangeEvent::file_event(id, "modify", payload.new_path));
    Ok(StatusCode::OK)
}

// Git Endpoints
pub async fn get_git_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<GitStatusSummary>, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    let status = GitManager::get_status(&nb.path).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError::new(e.to_string())),
        )
    })?;
    Ok(Json(status))
}

pub async fn git_commit_push(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CommitRequest>,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    GitManager::commit_and_push(&nb.path, &payload.message, &nb.git.remote, &nb.git.branch)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(ApiError::new(e.to_string())),
            )
        })?;
    Ok(StatusCode::OK)
}

pub async fn git_pull(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PullOutcome>, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    let outcome = GitManager::pull(&nb.path, &nb.git.remote, &nb.git.branch)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError::new(e.to_string())),
            )
        })?;
    Ok(Json(outcome))
}

#[derive(Deserialize)]
pub struct ConflictQuery {
    pub file: String,
}

pub async fn get_git_conflict(
    State(state): State<AppState>,
    Path(id): Path<String>,
    axum::extract::Query(query): axum::extract::Query<ConflictQuery>,
) -> Result<Json<ConflictDetail>, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    let detail = GitManager::get_conflict_detail(&nb.path, &query.file)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                Json(ApiError::new(e.to_string())),
            )
        })?;
    Ok(Json(detail))
}

pub async fn git_resolve_conflict(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ResolveConflictRequest>,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    let nb = find_notebook(&state, &id).await?;
    GitManager::resolve_conflict(
        &nb.path,
        &payload.path,
        &payload.merged_content,
        &nb.git.remote,
        &nb.git.branch,
    )
    .await
    .map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError::new(e.to_string())),
        )
    })?;
    Ok(StatusCode::OK)
}

#[derive(Deserialize)]
pub struct SettingsQueryParams {
    pub notebook_id: Option<String>,
}

#[derive(Serialize)]
pub struct SettingsResponse {
    pub schemas: Vec<crate::config::SettingDefinition>,
    pub global_settings: HashMap<String, HashMap<String, serde_json::Value>>,
    pub notebook_overrides: Option<HashMap<String, HashMap<String, serde_json::Value>>>,
    pub evaluated: HashMap<String, HashMap<String, serde_json::Value>>,
}

#[derive(Deserialize)]
pub struct UpdateSettingRequest {
    pub target_scope: String, // "global" | "notebook"
    pub notebook_id: Option<String>,
    pub namespace: String,
    pub key: String,
    pub value: Option<serde_json::Value>,
}

#[derive(Serialize)]
pub struct UpdateSettingResponse {
    pub namespace: String,
    pub key: String,
    pub evaluated_value: serde_json::Value,
}

pub async fn get_settings(
    State(state): State<AppState>,
    Query(params): Query<SettingsQueryParams>,
) -> Result<Json<SettingsResponse>, (StatusCode, Json<ApiError>)> {
    let plugin_mgr = crate::plugin::PluginManager::new(state.config_manager.plugins_dir());
    let schemas = plugin_mgr.collect_all_setting_definitions();

    let global_cfg = state.global_config.read().await;
    let global_settings = global_cfg.settings.clone();

    let (notebook_overrides, vault_cfg) = if let Some(ref nb_id) = params.notebook_id {
        if let Some(nb) = global_cfg.notebooks.iter().find(|n| &n.id == nb_id) {
            let v_cfg = state.config_manager.load_vault_config(&nb.path);
            let overrides = v_cfg.as_ref().map(|v| v.settings.clone());
            (overrides, v_cfg)
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    let evaluated = state.config_manager.evaluate_all_settings(&schemas, &global_cfg, vault_cfg.as_ref());

    Ok(Json(SettingsResponse {
        schemas,
        global_settings,
        notebook_overrides,
        evaluated,
    }))
}

pub async fn update_setting(
    State(state): State<AppState>,
    Json(payload): Json<UpdateSettingRequest>,
) -> Result<Json<UpdateSettingResponse>, (StatusCode, Json<ApiError>)> {
    let plugin_mgr = crate::plugin::PluginManager::new(state.config_manager.plugins_dir());
    let schemas = plugin_mgr.collect_all_setting_definitions();

    let def = schemas
        .iter()
        .find(|d| d.namespace == payload.namespace && d.key == payload.key)
        .ok_or_else(|| {
            (
                StatusCode::BAD_REQUEST,
                Json(ApiError::new(format!(
                    "Setting '{}.{}' not found",
                    payload.namespace, payload.key
                ))),
            )
        })?;

    // Scope validation
    match payload.target_scope.as_str() {
        "global" => {
            if def.scope == crate::config::SettingScope::ProjectOnly {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(ApiError::new(format!(
                        "Setting '{}.{}' is project-only and cannot be configured globally",
                        payload.namespace, payload.key
                    ))),
                ));
            }
        }
        "notebook" => {
            if def.scope == crate::config::SettingScope::GlobalOnly {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(ApiError::new(format!(
                        "Setting '{}.{}' is global-only and cannot be overridden per notebook",
                        payload.namespace, payload.key
                    ))),
                ));
            }
            if payload.notebook_id.is_none() {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(ApiError::new("notebook_id is required for notebook-scoped setting")),
                ));
            }
        }
        _ => {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ApiError::new("target_scope must be 'global' or 'notebook'")),
            ));
        }
    }

    // Type validation
    if let Some(ref val) = payload.value {
        if !val.is_null() {
            match def.setting_type {
                crate::config::SettingType::Number => {
                    if !val.is_number() {
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(ApiError::new("Value must be a number")),
                        ));
                    }
                    if let Some(num) = val.as_f64() {
                        if let Some(min) = def.min {
                            if num < min {
                                return Err((
                                    StatusCode::BAD_REQUEST,
                                    Json(ApiError::new(format!("Value must be >= {}", min))),
                                ));
                            }
                        }
                        if let Some(max) = def.max {
                            if num > max {
                                return Err((
                                    StatusCode::BAD_REQUEST,
                                    Json(ApiError::new(format!("Value must be <= {}", max))),
                                ));
                            }
                        }
                    }
                }
                crate::config::SettingType::Boolean => {
                    if !val.is_boolean() {
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(ApiError::new("Value must be a boolean")),
                        ));
                    }
                }
                crate::config::SettingType::String => {
                    if !val.is_string() {
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(ApiError::new("Value must be a string")),
                        ));
                    }
                }
                crate::config::SettingType::Select => {
                    let Some(s) = val.as_str() else {
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(ApiError::new("Value must be a string")),
                        ));
                    };
                    if let Some(ref opts) = def.options {
                        if !opts.iter().any(|o| o.value == s) {
                            return Err((
                                StatusCode::BAD_REQUEST,
                                Json(ApiError::new("Value does not match allowed options")),
                            ));
                        }
                    }
                }
                crate::config::SettingType::StringList => {
                    let Some(arr) = val.as_array() else {
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(ApiError::new("Value must be an array of strings")),
                        ));
                    };
                    if !arr.iter().all(|item| item.is_string()) {
                        return Err((
                            StatusCode::BAD_REQUEST,
                            Json(ApiError::new("All items in array must be strings")),
                        ));
                    }
                }
            }
        }
    }

    let mut vault_config_for_eval = None;
    let target_nb_id = payload.notebook_id.clone();

    if payload.target_scope == "global" {
        let mut global_cfg = state.global_config.write().await;
        if let Some(ref val) = payload.value {
            if !val.is_null() {
                global_cfg
                    .settings
                    .entry(payload.namespace.clone())
                    .or_default()
                    .insert(payload.key.clone(), val.clone());
            } else if let Some(ns) = global_cfg.settings.get_mut(&payload.namespace) {
                ns.remove(&payload.key);
            }
        } else if let Some(ns) = global_cfg.settings.get_mut(&payload.namespace) {
            ns.remove(&payload.key);
        }
        let yaml = serde_yaml::to_string(&*global_cfg).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError::new(e.to_string())),
            )
        })?;
        if let Err(e) = std::fs::write(state.config_manager.config_path(), yaml) {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError::new(format!("Failed to persist global config: {}", e))),
            ));
        }
    } else {
        let nb_id = payload.notebook_id.as_ref().unwrap();
        let cfg = state.global_config.read().await;
        let nb = cfg.notebooks.iter().find(|n| &n.id == nb_id).ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ApiError::new(format!("Notebook '{}' not found", nb_id))),
            )
        })?;
        let vault_dir = nb.path.clone();
        drop(cfg);

        let newtbook_meta = vault_dir.join(".newtbook");
        let _ = std::fs::create_dir_all(&newtbook_meta);
        let mut vault_cfg = state
            .config_manager
            .load_vault_config(&vault_dir)
            .unwrap_or_default();

        if let Some(ref val) = payload.value {
            if !val.is_null() {
                vault_cfg
                    .settings
                    .entry(payload.namespace.clone())
                    .or_default()
                    .insert(payload.key.clone(), val.clone());
            } else if let Some(ns) = vault_cfg.settings.get_mut(&payload.namespace) {
                ns.remove(&payload.key);
            }
        } else if let Some(ns) = vault_cfg.settings.get_mut(&payload.namespace) {
            ns.remove(&payload.key);
        }

        let yaml = serde_yaml::to_string(&vault_cfg).map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError::new(e.to_string())),
            )
        })?;
        if let Err(e) = std::fs::write(newtbook_meta.join("config.yaml"), yaml) {
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError::new(format!("Failed to persist vault config: {}", e))),
            ));
        }
        vault_config_for_eval = Some(vault_cfg);
    }

    // Evaluate
    let global_cfg = state.global_config.read().await;
    let evaluated_value = state.config_manager.evaluate_setting(
        def,
        &global_cfg,
        vault_config_for_eval.as_ref(),
    );

    // Broadcast over WebSocket
    let _ = state.event_hub.send(VaultChangeEvent::setting_event(
        target_nb_id.unwrap_or_else(|| "global".to_string()),
        payload.namespace.clone(),
        payload.key.clone(),
        evaluated_value.clone(),
    ));

    Ok(Json(UpdateSettingResponse {
        namespace: payload.namespace,
        key: payload.key,
        evaluated_value,
    }))
}

pub async fn list_plugins(
    State(state): State<AppState>,
) -> Json<Vec<crate::plugin::PluginManifest>> {
    let mgr = crate::plugin::PluginManager::new(state.config_manager.plugins_dir());
    let list = mgr.discover_plugins().into_iter().map(|p| p.manifest).collect();
    Json(list)
}

pub async fn get_plugin_client_script(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, (StatusCode, Json<ApiError>)> {
    let mgr = crate::plugin::PluginManager::new(state.config_manager.plugins_dir());
    let plugin = mgr
        .discover_plugins()
        .into_iter()
        .find(|p| p.manifest.id == id);

    let Some(plugin) = plugin else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ApiError::new(format!("Plugin '{}' not found", id))),
        ));
    };

    let entry = plugin.manifest.client_entry.unwrap_or_else(|| "client.js".to_string());
    let script_path = plugin.dir.join(entry);
    if !script_path.is_file() {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ApiError::new("Client script not found")),
        ));
    }

    let code = std::fs::read_to_string(&script_path).map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError::new(e.to_string())),
        )
    })?;

    Ok((
        [("content-type", "application/javascript")],
        code,
    ))
}

#[derive(Debug, Deserialize, Serialize)]
pub struct PluginLogPayload {
    pub level: Option<String>,
    pub action_id: Option<String>,
    pub note_path: Option<String>,
    pub message: String,
    pub stack: Option<String>,
}

pub async fn log_plugin_event(
    Path(id): Path<String>,
    Json(payload): Json<PluginLogPayload>,
) -> StatusCode {
    let level = payload.level.as_deref().unwrap_or("error");
    let action_id = payload.action_id.as_deref().unwrap_or("unknown");
    let note_path = payload.note_path.as_deref().unwrap_or("");

    match level {
        "warn" | "warning" => {
            tracing::warn!(
                plugin = %id,
                action = %action_id,
                path = %note_path,
                stack = ?payload.stack,
                "{}",
                payload.message
            );
        }
        "info" => {
            tracing::info!(
                plugin = %id,
                action = %action_id,
                path = %note_path,
                "{}",
                payload.message
            );
        }
        _ => {
            tracing::error!(
                plugin = %id,
                action = %action_id,
                path = %note_path,
                stack = ?payload.stack,
                "{}",
                payload.message
            );
        }
    }

    StatusCode::OK
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: AppState) {
    let mut rx = state.event_hub.subscribe();

    loop {
        tokio::select! {
            event = rx.recv() => {
                match event {
                    Ok(evt) => {
                        if let Ok(json) = serde_json::to_string(&evt) {
                            if socket.send(Message::Text(json)).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            msg = socket.recv() => {
                match msg {
                    Some(Ok(Message::Ping(payload))) => {
                        if socket.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    _ => {}
                }
            }
        }
    }
}

#[derive(Deserialize)]
pub struct McpMessageQuery {
    #[serde(rename = "sessionId")]
    pub session_id: String,
}

pub async fn mcp_sse_handler(
    State(state): State<AppState>,
) -> Result<Sse<impl Stream<Item = Result<Event, std::convert::Infallible>>>, (StatusCode, Json<ApiError>)> {
    let mcp_enabled = crate::mcp::get_mcp_bool_setting(&state, "enabled", true).await;
    if !mcp_enabled {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ApiError::new("MCP server is disabled in Newtbook settings")),
        ));
    }

    let (session_id, rx) = state.mcp_sessions.create_session().await;
    let endpoint_url = format!("/mcp/message?sessionId={}", session_id);
    let initial_event = Ok(Event::default().event("endpoint").data(endpoint_url));

    let stream = stream::unfold((rx, state.clone(), session_id.clone()), |(mut rx, state, session_id)| async move {
        match rx.recv().await {
            Some(msg) => {
                let event = Ok(Event::default().event("message").data(msg));
                Some((event, (rx, state, session_id)))
            }
            None => {
                state.mcp_sessions.remove_session(&session_id).await;
                None
            }
        }
    });

    let combined = stream::once(async move { initial_event }).chain(stream);

    Ok(Sse::new(combined).keep_alive(KeepAlive::default()))
}

pub async fn mcp_message_handler(
    State(state): State<AppState>,
    Query(query): Query<McpMessageQuery>,
    Json(payload): Json<crate::mcp::JsonRpcRequest>,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    if !state.mcp_sessions.has_session(&query.session_id).await {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ApiError::new(format!("MCP session '{}' not found", query.session_id))),
        ));
    }

    if let Some(response) = crate::mcp::dispatch_mcp_request(&state, payload).await {
        let json_str = serde_json::to_string(&response).map_err(|e| {
            (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiError::new(e.to_string())))
        })?;
        state.mcp_sessions.send_to_session(&query.session_id, json_str).await;
    }

    Ok(StatusCode::ACCEPTED)
}

