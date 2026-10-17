use std::path::{Path, PathBuf};
use std::sync::Arc;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use crate::vault::is_protected_path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VaultChangeEvent {
    pub notebook_id: String,
    pub kind: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evaluated_value: Option<serde_json::Value>,
}

impl VaultChangeEvent {
    pub fn file_event(
        notebook_id: impl Into<String>,
        kind: impl Into<String>,
        path: impl Into<String>,
    ) -> Self {
        Self {
            notebook_id: notebook_id.into(),
            kind: kind.into(),
            path: path.into(),
            namespace: None,
            key: None,
            evaluated_value: None,
        }
    }

    pub fn setting_event(
        notebook_id: impl Into<String>,
        namespace: impl Into<String>,
        key: impl Into<String>,
        evaluated_value: serde_json::Value,
    ) -> Self {
        let ns = namespace.into();
        let k = key.into();
        Self {
            notebook_id: notebook_id.into(),
            kind: "setting_changed".to_string(),
            path: format!("{}/{}", ns, k),
            namespace: Some(ns),
            key: Some(k),
            evaluated_value: Some(evaluated_value),
        }
    }
}

pub struct VaultWatcher {
    _watcher: RecommendedWatcher,
    pub tx: broadcast::Sender<VaultChangeEvent>,
}

impl VaultWatcher {
    pub fn new(notebook_id: String, vault_root: PathBuf) -> anyhow::Result<(Self, broadcast::Receiver<VaultChangeEvent>)> {
        let (tx, rx) = broadcast::channel(100);
        let tx_clone = tx.clone();
        let root_clone = vault_root.clone();

        let mut watcher = RecommendedWatcher::new(
            move |res: notify::Result<Event>| {
                if let Ok(event) = res {
                    let kind_str = match event.kind {
                        EventKind::Create(_) => "create",
                        EventKind::Modify(_) => "modify",
                        EventKind::Remove(_) => "remove",
                        _ => return,
                    };

                    for path in event.paths {
                        if let Ok(rel) = path.strip_prefix(&root_clone) {
                            if !is_protected_path(rel) {
                                let rel_str = rel.to_string_lossy().replace('\\', "/");
                                if !rel_str.is_empty() {
                                    let _ = tx_clone.send(VaultChangeEvent {
                                        notebook_id: notebook_id.clone(),
                                        kind: kind_str.to_string(),
                                        path: rel_str,
                                        namespace: None,
                                        key: None,
                                        evaluated_value: None,
                                    });
                                }
                            }
                        }
                    }
                }
            },
            notify::Config::default(),
        )?;

        watcher.watch(Path::new(&vault_root), RecursiveMode::Recursive)?;

        Ok((Self { _watcher: watcher, tx }, rx))
    }
}

pub type EventHub = Arc<broadcast::Sender<VaultChangeEvent>>;
