use std::path::PathBuf;
use serde::{Deserialize, Serialize};
use tokio::process::Command;
use tracing::{error, info};
use crate::git::GitManager;
use crate::config::{
    core_setting_definitions, SelectOption, SettingDefinition, SettingScope, SettingType,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PluginSettingDefinition {
    pub key: String,
    pub label: String,
    pub description: String,
    #[serde(rename = "type")]
    pub setting_type: SettingType,
    pub scope: SettingScope,
    pub default: serde_json::Value,
    #[serde(default)]
    pub options: Option<Vec<SelectOption>>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PluginManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub client_entry: Option<String>,
    pub server_entry: Option<String>,
    pub schedule_secs: Option<u64>,
    #[serde(default)]
    pub auto_commit: bool,
    #[serde(default)]
    pub settings: Vec<PluginSettingDefinition>,
}

impl PluginManifest {
    pub fn to_setting_definitions(&self) -> Vec<SettingDefinition> {
        self.settings
            .iter()
            .map(|s| SettingDefinition {
                namespace: self.id.clone(),
                key: s.key.clone(),
                label: s.label.clone(),
                description: s.description.clone(),
                setting_type: s.setting_type.clone(),
                scope: s.scope.clone(),
                default: s.default.clone(),
                options: s.options.clone(),
                min: s.min,
                max: s.max,
            })
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredPlugin {
    pub manifest: PluginManifest,
    pub dir: PathBuf,
}

pub struct PluginManager {
    plugins_dir: PathBuf,
}

impl PluginManager {
    pub fn new(plugins_dir: PathBuf) -> Self {
        Self { plugins_dir }
    }

    pub fn discover_plugins(&self) -> Vec<DiscoveredPlugin> {
        let mut plugins = Vec::new();
        if !self.plugins_dir.is_dir() {
            return plugins;
        }

        let Ok(entries) = std::fs::read_dir(&self.plugins_dir) else {
            return plugins;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let manifest_file = path.join("manifest.json");
                if manifest_file.is_file() {
                    if let Ok(content) = std::fs::read_to_string(&manifest_file) {
                        if let Ok(manifest) = serde_json::from_str::<PluginManifest>(&content) {
                            plugins.push(DiscoveredPlugin {
                                manifest,
                                dir: path,
                            });
                        }
                    }
                }
            }
        }

        plugins
    }

    pub fn sync_plugin_showcase_pages(&self, vault_path: &std::path::Path) {
        let plugins_showcase_dir = vault_path.join("Plugins");
        for plugin in self.discover_plugins() {
            let plugin_showcase_dir = plugin.dir.join("showcase");
            if plugin_showcase_dir.is_dir() {
                if let Ok(entries) = std::fs::read_dir(&plugin_showcase_dir) {
                    let _ = std::fs::create_dir_all(&plugins_showcase_dir);
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_file() {
                            let file_name = entry.file_name();
                            let target = plugins_showcase_dir.join(&file_name);
                            if !target.exists() {
                                let _ = std::fs::copy(&path, &target);
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn spawn_plugin_schedulers(
        &self,
        vault_path: PathBuf,
        git_remote: String,
        git_branch: String,
    ) -> Vec<tokio::task::JoinHandle<()>> {
        let plugins = self.discover_plugins();
        let mut handles = Vec::new();

        for plugin in plugins {
            let Some(schedule) = plugin.manifest.schedule_secs else {
                continue;
            };
            let Some(server_entry) = plugin.manifest.server_entry.clone() else {
                continue;
            };

            let plugin_dir = plugin.dir.clone();
            let vault_clone = vault_path.clone();
            let remote_clone = git_remote.clone();
            let branch_clone = git_branch.clone();
            let auto_commit = plugin.manifest.auto_commit;
            let plugin_id = plugin.manifest.id.clone();

            let handle = tokio::spawn(async move {
                let mut interval = tokio::time::interval(std::time::Duration::from_secs(schedule));
                loop {
                    interval.tick().await;
                    info!("Executing server background worker for plugin '{}'", plugin_id);

                    let script_path = plugin_dir.join(&server_entry);
                    if script_path.exists() {
                        let res = Command::new("sh")
                            .arg(&script_path)
                            .env("NEWTBOOK_VAULT_PATH", &vault_clone)
                            .env("NEWTBOOK_PLUGIN_DIR", &plugin_dir)
                            .current_dir(&plugin_dir)
                            .output()
                            .await;

                        match res {
                            Ok(output) => {
                                if !output.status.success() {
                                    error!(
                                        "Plugin '{}' worker failed: {}",
                                        plugin_id,
                                        String::from_utf8_lossy(&output.stderr)
                                    );
                                } else if auto_commit && GitManager::is_git_repo(&vault_clone) {
                                    let commit_msg = format!("auto(plugin): {} generated updates", plugin_id);
                                    let _ = GitManager::commit_and_push(
                                        &vault_clone,
                                        &commit_msg,
                                        &remote_clone,
                                        &branch_clone,
                                    )
                                    .await;
                                }
                            }
                            Err(e) => {
                                error!("Plugin '{}' execution error: {}", plugin_id, e);
                            }
                        }
                    }
                }
            });

            handles.push(handle);
        }

        handles
    }

    pub fn collect_all_setting_definitions(&self) -> Vec<SettingDefinition> {
        let mut defs = core_setting_definitions();
        for plugin in self.discover_plugins() {
            defs.extend(plugin.manifest.to_setting_definitions());
        }
        defs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_discover_plugins() {
        let tmp = tempdir().unwrap();
        let plugins_dir = tmp.path().join("plugins");
        let yt_plugin = plugins_dir.join("youtube-embed");
        std::fs::create_dir_all(&yt_plugin).unwrap();

        let manifest = PluginManifest {
            id: "youtube-embed".to_string(),
            name: "YouTube Embedder".to_string(),
            version: "1.0.0".to_string(),
            description: Some("Embeds YouTube videos".to_string()),
            client_entry: Some("client.js".to_string()),
            server_entry: None,
            schedule_secs: None,
            auto_commit: false,
            settings: vec![],
        };
        std::fs::write(
            yt_plugin.join("manifest.json"),
            serde_json::to_string(&manifest).unwrap(),
        )
        .unwrap();

        let mgr = PluginManager::new(plugins_dir);
        let list = mgr.discover_plugins();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].manifest.id, "youtube-embed");
        assert_eq!(list[0].manifest.name, "YouTube Embedder");
    }

    #[test]
    fn test_plugin_manifest_with_settings() {
        let json_data = r#"{
            "id": "my-plugin",
            "name": "My Plugin",
            "version": "1.0.0",
            "settings": [
                {
                    "key": "player_width",
                    "label": "Player Width",
                    "description": "Width in px",
                    "type": "number",
                    "scope": "global_with_override",
                    "default": 640,
                    "min": 200,
                    "max": 1920
                },
                {
                    "key": "show_captions",
                    "label": "Show Captions",
                    "description": "Auto enable CC",
                    "type": "boolean",
                    "scope": "global_only",
                    "default": false
                }
            ]
        }"#;

        let manifest: PluginManifest = serde_json::from_str(json_data).unwrap();
        assert_eq!(manifest.id, "my-plugin");
        assert_eq!(manifest.settings.len(), 2);
        assert_eq!(manifest.settings[0].key, "player_width");
        assert_eq!(manifest.settings[0].setting_type, SettingType::Number);
        assert_eq!(manifest.settings[0].scope, SettingScope::GlobalWithOverride);
        assert_eq!(manifest.settings[0].default, serde_json::json!(640));

        let defs = manifest.to_setting_definitions();
        assert_eq!(defs.len(), 2);
        assert_eq!(defs[0].namespace, "my-plugin");
        assert_eq!(defs[0].key, "player_width");
        assert_eq!(defs[1].scope, SettingScope::GlobalOnly);
    }

    #[tokio::test]
    async fn test_plugin_server_worker_with_auto_commit() {
        let tmp = tempdir().unwrap();
        let plugins_dir = tmp.path().join("plugins");
        let test_plugin = plugins_dir.join("daily-generator");
        std::fs::create_dir_all(&test_plugin).unwrap();

        let manifest = PluginManifest {
            id: "daily-generator".to_string(),
            name: "Daily Generator".to_string(),
            version: "0.1.0".to_string(),
            description: None,
            client_entry: None,
            server_entry: Some("worker.sh".to_string()),
            schedule_secs: Some(1),
            auto_commit: true,
            settings: vec![],
        };
        std::fs::write(
            test_plugin.join("manifest.json"),
            serde_json::to_string(&manifest).unwrap(),
        )
        .unwrap();

        // Worker script writes to $NEWTBOOK_VAULT_PATH/Daily.md
        let worker_script = "#!/bin/sh\necho '# Daily Generated Note' > \"$NEWTBOOK_VAULT_PATH/Daily.md\"\n";
        std::fs::write(test_plugin.join("worker.sh"), worker_script).unwrap();

        let vault_dir = tmp.path().join("vault");
        std::fs::create_dir_all(&vault_dir).unwrap();

        let mgr = PluginManager::new(plugins_dir);
        let handles = mgr.spawn_plugin_schedulers(vault_dir.clone(), "origin".to_string(), "main".to_string());
        assert_eq!(handles.len(), 1);

        // Wait a short time for worker to run once
        tokio::time::sleep(std::time::Duration::from_millis(1200)).await;

        assert!(vault_dir.join("Daily.md").exists());
        let text = std::fs::read_to_string(vault_dir.join("Daily.md")).unwrap();
        assert!(text.contains("Daily Generated Note"));

        handles[0].abort();
    }
}
