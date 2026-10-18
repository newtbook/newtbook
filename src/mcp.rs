use std::collections::HashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender}, RwLock};
use crate::server::AppState;
use crate::vault::TagNoteRef;

pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    #[serde(default)]
    pub id: Option<serde_json::Value>,
    pub method: String,
    #[serde(default)]
    pub params: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct JsonRpcError {
    pub code: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
}

impl JsonRpcResponse {
    pub fn success(id: Option<serde_json::Value>, result: serde_json::Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn error(id: Option<serde_json::Value>, code: i64, message: impl Into<String>) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError {
                code,
                message: message.into(),
                data: None,
            }),
        }
    }
}

#[derive(Clone, Default)]
pub struct McpSessionManager {
    sessions: Arc<RwLock<HashMap<String, UnboundedSender<String>>>>,
}

impl McpSessionManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn create_session(&self) -> (String, UnboundedReceiver<String>) {
        let session_id = uuid::Uuid::new_v4().to_string();
        let (tx, rx) = unbounded_channel();
        let mut map = self.sessions.write().await;
        map.insert(session_id.clone(), tx);
        (session_id, rx)
    }

    pub async fn send_to_session(&self, session_id: &str, message: String) -> bool {
        let mut map = self.sessions.write().await;
        if let Some(tx) = map.get(session_id) {
            if tx.send(message).is_ok() {
                true
            } else {
                map.remove(session_id);
                false
            }
        } else {
            false
        }
    }

    pub async fn remove_session(&self, session_id: &str) {
        let mut map = self.sessions.write().await;
        map.remove(session_id);
    }

    pub async fn has_session(&self, session_id: &str) -> bool {
        let map = self.sessions.read().await;
        map.contains_key(session_id)
    }
}

pub fn handle_initialize(id: Option<serde_json::Value>) -> JsonRpcResponse {
    JsonRpcResponse::success(
        id,
        serde_json::json!({
            "protocolVersion": MCP_PROTOCOL_VERSION,
            "capabilities": {
                "tools": {
                    "listChanged": false
                }
            },
            "serverInfo": {
                "name": "newtbook",
                "version": "0.1.0"
            }
        }),
    )
}

pub fn handle_ping(id: Option<serde_json::Value>) -> JsonRpcResponse {
    JsonRpcResponse::success(id, serde_json::json!({}))
}

pub fn get_tools_list() -> serde_json::Value {
    serde_json::json!({
        "tools": [
            {
                "name": "list_notebooks",
                "description": "Lists all configured notebooks/vaults and their metadata",
                "inputSchema": {
                    "type": "object",
                    "properties": {}
                }
            },
            {
                "name": "list_notes",
                "description": "Lists all markdown notes with their titles and tags in a notebook",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "notebook_id": {
                            "type": "string",
                            "description": "Optional notebook ID. Uses default notebook if omitted"
                        }
                    }
                }
            },
            {
                "name": "read_note",
                "description": "Reads the raw markdown content and metadata of a note",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": {
                            "type": "string",
                            "description": "Relative note path (e.g. 'folder/Note.md' or 'Note.md')"
                        },
                        "notebook_id": {
                            "type": "string",
                            "description": "Optional notebook ID"
                        }
                    },
                    "required": ["path"]
                }
            },
            {
                "name": "write_note",
                "description": "Creates or updates a markdown note file",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "path": {
                            "type": "string",
                            "description": "Relative note path (e.g. 'folder/Note.md' or 'Note.md')"
                        },
                        "content": {
                            "type": "string",
                            "description": "Markdown content to write to the note"
                        },
                        "notebook_id": {
                            "type": "string",
                            "description": "Optional notebook ID"
                        }
                    },
                    "required": ["path", "content"]
                }
            },
            {
                "name": "list_tags",
                "description": "Lists all unique tags and note counts in a notebook",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "notebook_id": {
                            "type": "string",
                            "description": "Optional notebook ID"
                        }
                    }
                }
            },
            {
                "name": "filter_notes_by_tags",
                "description": "Filters notes in a notebook matching ALL specified tags (AND intersection)",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "tags": {
                            "type": "array",
                            "items": { "type": "string" },
                            "description": "List of tags to filter by"
                        },
                        "notebook_id": {
                            "type": "string",
                            "description": "Optional notebook ID"
                        }
                    },
                    "required": ["tags"]
                }
            }
        ]
    })
}

pub async fn get_mcp_bool_setting(state: &AppState, key: &str, default: bool) -> bool {
    let cfg = state.global_config.read().await;
    cfg.settings
        .get("mcp")
        .and_then(|ns| ns.get(key))
        .and_then(|v| v.as_bool())
        .unwrap_or(default)
}

pub async fn get_mcp_string_setting(state: &AppState, key: &str, default: &str) -> String {
    let cfg = state.global_config.read().await;
    cfg.settings
        .get("mcp")
        .and_then(|ns| ns.get(key))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|| default.to_string())
}

pub async fn resolve_target_notebook(
    state: &AppState,
    notebook_id: Option<&str>,
) -> Result<crate::config::ResolvedNotebook, String> {
    let cfg = state.global_config.read().await;
    let target_id = if let Some(id) = notebook_id {
        if !id.trim().is_empty() {
            Some(id.trim().to_string())
        } else {
            None
        }
    } else {
        None
    };

    let id_to_find = match target_id {
        Some(id) => id,
        None => {
            let default_setting = get_mcp_string_setting(state, "default_notebook", "").await;
            if !default_setting.is_empty() {
                default_setting
            } else if let Some(first) = cfg.notebooks.first() {
                first.id.clone()
            } else {
                return Err("No notebooks configured in Newtbook".to_string());
            }
        }
    };

    if let Some(nb) = cfg.notebooks.iter().find(|n| n.id == id_to_find) {
        Ok(state.config_manager.resolve_notebook(nb))
    } else {
        Err(format!("Notebook '{}' not found", id_to_find))
    }
}

pub async fn handle_tool_call(
    state: &AppState,
    tool_name: &str,
    args: &serde_json::Value,
) -> Result<serde_json::Value, String> {
    match tool_name {
        "list_notebooks" => {
            let cfg = state.global_config.read().await;
            let list: Vec<serde_json::Value> = cfg
                .notebooks
                .iter()
                .map(|nb| {
                    let resolved = state.config_manager.resolve_notebook(nb);
                    serde_json::json!({
                        "id": resolved.id,
                        "name": resolved.name,
                        "path": resolved.path.to_string_lossy(),
                    })
                })
                .collect();
            Ok(serde_json::json!(list))
        }
        "list_notes" => {
            let nb_id = args.get("notebook_id").and_then(|v| v.as_str());
            let nb = resolve_target_notebook(state, nb_id).await?;
            let notes = crate::vault::list_vault_notes(&nb.path)
                .map_err(|e| format!("Failed to list notes: {}", e))?;
            Ok(serde_json::to_value(notes).unwrap_or_default())
        }
        "read_note" => {
            let path = args
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required parameter 'path'".to_string())?;
            let nb_id = args.get("notebook_id").and_then(|v| v.as_str());
            let nb = resolve_target_notebook(state, nb_id).await?;
            let detail = crate::note::read_note(&nb.path, path)
                .map_err(|e| format!("Failed to read note '{}': {}", path, e))?;
            Ok(serde_json::to_value(detail).unwrap_or_default())
        }
        "write_note" => {
            let read_only = get_mcp_bool_setting(state, "read_only", false).await;
            if read_only {
                return Err("MCP server is in read-only mode; modifying notes is forbidden.".to_string());
            }

            let path = args
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required parameter 'path'".to_string())?;
            let content = args
                .get("content")
                .and_then(|v| v.as_str())
                .ok_or_else(|| "Missing required parameter 'content'".to_string())?;
            let nb_id = args.get("notebook_id").and_then(|v| v.as_str());
            let nb = resolve_target_notebook(state, nb_id).await?;

            crate::note::write_note(&nb.path, path, content)
                .map_err(|e| format!("Failed to write note '{}': {}", path, e))?;
            Ok(serde_json::json!({
                "message": format!("Note '{}' successfully written.", path),
                "path": path,
                "notebook_id": nb.id,
            }))
        }
        "list_tags" => {
            let nb_id = args.get("notebook_id").and_then(|v| v.as_str());
            let nb = resolve_target_notebook(state, nb_id).await?;
            let summaries = crate::vault::build_tag_index(&nb.path)
                .map_err(|e| format!("Failed to build tag index: {}", e))?;
            let tag_counts: Vec<serde_json::Value> = summaries
                .into_iter()
                .map(|s| serde_json::json!({ "tag": s.tag, "count": s.count }))
                .collect();
            Ok(serde_json::json!(tag_counts))
        }
        "filter_notes_by_tags" => {
            let tags = args
                .get("tags")
                .and_then(|v| v.as_array())
                .ok_or_else(|| "Missing required parameter 'tags'".to_string())?;
            let tag_strings: Vec<String> = tags
                .iter()
                .filter_map(|t| t.as_str().map(|s| s.trim_start_matches('#').to_string()))
                .filter(|s| !s.is_empty())
                .collect();
            let nb_id = args.get("notebook_id").and_then(|v| v.as_str());
            let nb = resolve_target_notebook(state, nb_id).await?;
            let summaries = crate::vault::build_tag_index(&nb.path)
                .map_err(|e| format!("Failed to build tag index: {}", e))?;

            if tag_strings.is_empty() {
                let notes = crate::vault::list_vault_notes(&nb.path)
                    .map_err(|e| format!("Failed to list notes: {}", e))?;
                return Ok(serde_json::to_value(notes).unwrap_or_default());
            }

            let mut matching_notes: Option<HashMap<String, TagNoteRef>> = None;
            for tag in &tag_strings {
                let notes_for_tag: HashMap<String, TagNoteRef> = summaries
                    .iter()
                    .find(|s| &s.tag == tag)
                    .map(|s| s.notes.iter().map(|n| (n.path.clone(), n.clone())).collect())
                    .unwrap_or_default();

                match matching_notes {
                    None => matching_notes = Some(notes_for_tag),
                    Some(current) => {
                        let intersected: HashMap<String, TagNoteRef> = current
                            .into_iter()
                            .filter(|(path, _)| notes_for_tag.contains_key(path))
                            .collect();
                        matching_notes = Some(intersected);
                    }
                }
            }

            let mut result: Vec<TagNoteRef> = matching_notes
                .unwrap_or_default()
                .into_values()
                .collect();
            result.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
            Ok(serde_json::to_value(result).unwrap_or_default())
        }
        _ => Err(format!("Unknown tool: {}", tool_name)),
    }
}

pub async fn dispatch_mcp_request(
    state: &AppState,
    req: JsonRpcRequest,
) -> Option<JsonRpcResponse> {
    let mcp_enabled = get_mcp_bool_setting(state, "enabled", true).await;

    if !mcp_enabled {
        return Some(JsonRpcResponse::error(
            req.id,
            -32603,
            "MCP server is currently disabled in Newtbook settings.",
        ));
    }

    match req.method.as_str() {
        "initialize" => Some(handle_initialize(req.id)),
        "notifications/initialized" => None,
        "ping" => Some(handle_ping(req.id)),
        "tools/list" => Some(JsonRpcResponse::success(req.id, get_tools_list())),
        "tools/call" => {
            let params = req.params.unwrap_or_default();
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let arguments = params
                .get("arguments")
                .cloned()
                .unwrap_or(serde_json::json!({}));

            match handle_tool_call(state, tool_name, &arguments).await {
                Ok(val) => {
                    let formatted = serde_json::to_string_pretty(&val)
                        .unwrap_or_else(|_| val.to_string());
                    Some(JsonRpcResponse::success(
                        req.id,
                        serde_json::json!({
                            "content": [
                                {
                                    "type": "text",
                                    "text": formatted
                                }
                            ],
                            "isError": false
                        }),
                    ))
                }
                Err(err_msg) => Some(JsonRpcResponse::success(
                    req.id,
                    serde_json::json!({
                        "content": [
                            {
                                "type": "text",
                                "text": err_msg
                            }
                        ],
                        "isError": true
                    }),
                )),
            }
        }
        unknown => Some(JsonRpcResponse::error(
            req.id,
            -32601,
            format!("Method not found: {}", unknown),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use tokio::sync::broadcast;
    use crate::config::{ConfigManager, NotebookConfig};

    async fn create_test_app_state() -> (AppState, tempfile::TempDir) {
        let tmp = tempdir().unwrap();
        let config_dir = tmp.path().join("config");
        let vault_dir = tmp.path().join("vault");
        std::fs::create_dir_all(&config_dir).unwrap();
        std::fs::create_dir_all(&vault_dir).unwrap();

        // Create initial notes
        let note1 = "---\ntitle: Note Alpha\ntags:\n  - tech\n  - rust\n---\n# Note Alpha\nSome body with #guide.";
        let note2 = "---\ntitle: Note Beta\ntags:\n  - tech\n---\n# Note Beta\nOnly tech tag here.";
        std::fs::write(vault_dir.join("Alpha.md"), note1).unwrap();
        std::fs::write(vault_dir.join("Beta.md"), note2).unwrap();

        let config_mgr = Arc::new(ConfigManager::new(Some(config_dir)).unwrap());
        let mut global_cfg = config_mgr.load_or_init().unwrap();

        let nb = NotebookConfig {
            id: "nb-test".to_string(),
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
            mcp_sessions: McpSessionManager::new(),
        };

        (state, tmp)
    }

    #[tokio::test]
    async fn test_mcp_session_manager() {
        let manager = McpSessionManager::new();
        let (session_id, mut rx) = manager.create_session().await;

        assert!(manager.has_session(&session_id).await);

        let sent = manager.send_to_session(&session_id, "hello".to_string()).await;
        assert!(sent);

        let received = rx.recv().await.unwrap();
        assert_eq!(received, "hello");

        manager.remove_session(&session_id).await;
        assert!(!manager.has_session(&session_id).await);
    }

    #[test]
    fn test_handle_initialize() {
        let req_id = Some(serde_json::json!(1));
        let res = handle_initialize(req_id.clone());

        assert_eq!(res.jsonrpc, "2.0");
        assert_eq!(res.id, req_id);
        let result = res.result.unwrap();
        assert_eq!(result["protocolVersion"], MCP_PROTOCOL_VERSION);
        assert_eq!(result["serverInfo"]["name"], "newtbook");
    }

    #[test]
    fn test_handle_ping() {
        let req_id = Some(serde_json::json!("ping-123"));
        let res = handle_ping(req_id.clone());

        assert_eq!(res.jsonrpc, "2.0");
        assert_eq!(res.id, req_id);
        assert_eq!(res.result.unwrap(), serde_json::json!({}));
    }

    #[tokio::test]
    async fn test_tool_list_notebooks_notes_read() {
        let (state, _tmp) = create_test_app_state().await;

        // 1. list_notebooks
        let nbs = handle_tool_call(&state, "list_notebooks", &serde_json::json!({})).await.unwrap();
        let nbs_arr = nbs.as_array().unwrap();
        assert_eq!(nbs_arr.len(), 1);
        assert_eq!(nbs_arr[0]["id"], "nb-test");

        // 2. list_notes
        let notes = handle_tool_call(&state, "list_notes", &serde_json::json!({})).await.unwrap();
        let notes_arr = notes.as_array().unwrap();
        assert_eq!(notes_arr.len(), 2);

        // 3. read_note
        let read = handle_tool_call(&state, "read_note", &serde_json::json!({ "path": "Alpha.md" })).await.unwrap();
        assert_eq!(read["path"], "Alpha.md");
        assert!(read["content"].as_str().unwrap().contains("Note Alpha"));
    }

    #[tokio::test]
    async fn test_tool_write_note_and_read_only() {
        let (state, _tmp) = create_test_app_state().await;

        // 1. write_note succeeds
        let write_res = handle_tool_call(
            &state,
            "write_note",
            &serde_json::json!({ "path": "Gamma.md", "content": "# Gamma Note\nHello world" }),
        ).await;
        assert!(write_res.is_ok());

        // Verify read back
        let read = handle_tool_call(&state, "read_note", &serde_json::json!({ "path": "Gamma.md" })).await.unwrap();
        assert_eq!(read["body"], "# Gamma Note\nHello world");

        // 2. Set read_only = true in global config
        {
            let mut cfg = state.global_config.write().await;
            let mut mcp_settings = HashMap::new();
            mcp_settings.insert("read_only".to_string(), serde_json::json!(true));
            cfg.settings.insert("mcp".to_string(), mcp_settings);
        }

        // write_note should now fail
        let write_fail = handle_tool_call(
            &state,
            "write_note",
            &serde_json::json!({ "path": "Delta.md", "content": "Should not write" }),
        ).await;
        assert!(write_fail.is_err());
        assert!(write_fail.unwrap_err().contains("read-only mode"));
    }

    #[tokio::test]
    async fn test_tool_tags_and_filter() {
        let (state, _tmp) = create_test_app_state().await;

        // 1. list_tags
        let tags = handle_tool_call(&state, "list_tags", &serde_json::json!({})).await.unwrap();
        let tags_arr = tags.as_array().unwrap();
        let tech_tag = tags_arr.iter().find(|t| t["tag"] == "tech").unwrap();
        assert_eq!(tech_tag["count"], 2);

        // 2. filter_notes_by_tags with "tech" (matches both Alpha and Beta)
        let filtered_tech = handle_tool_call(
            &state,
            "filter_notes_by_tags",
            &serde_json::json!({ "tags": ["tech"] }),
        ).await.unwrap();
        assert_eq!(filtered_tech.as_array().unwrap().len(), 2);

        // 3. filter_notes_by_tags with "tech" AND "rust" (matches only Alpha)
        let filtered_both = handle_tool_call(
            &state,
            "filter_notes_by_tags",
            &serde_json::json!({ "tags": ["tech", "rust"] }),
        ).await.unwrap();
        let both_arr = filtered_both.as_array().unwrap();
        assert_eq!(both_arr.len(), 1);
        assert_eq!(both_arr[0]["path"], "Alpha.md");
    }

    #[tokio::test]
    async fn test_dispatch_mcp_request() {
        let (state, _tmp) = create_test_app_state().await;

        // initialize
        let init_req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::json!(1)),
            method: "initialize".to_string(),
            params: None,
        };
        let init_res = dispatch_mcp_request(&state, init_req).await.unwrap();
        assert_eq!(init_res.id, Some(serde_json::json!(1)));
        assert_eq!(init_res.result.unwrap()["serverInfo"]["name"], "newtbook");

        // tools/list
        let list_req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::json!(2)),
            method: "tools/list".to_string(),
            params: None,
        };
        let list_res = dispatch_mcp_request(&state, list_req).await.unwrap();
        let tools = list_res.result.unwrap()["tools"].as_array().unwrap().clone();
        assert_eq!(tools.len(), 6);

        // tools/call list_notebooks
        let call_req = JsonRpcRequest {
            jsonrpc: "2.0".to_string(),
            id: Some(serde_json::json!(3)),
            method: "tools/call".to_string(),
            params: Some(serde_json::json!({
                "name": "list_notebooks",
                "arguments": {}
            })),
        };
        let call_res = dispatch_mcp_request(&state, call_req).await.unwrap();
        let content = call_res.result.unwrap()["content"].as_array().unwrap().clone();
        assert_eq!(content[0]["type"], "text");
    }
}
