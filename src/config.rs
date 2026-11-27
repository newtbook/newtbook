use std::collections::HashMap;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use anyhow::{Context, Result};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SettingType {
    String,
    Number,
    Boolean,
    Select,
    StringList,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SettingScope {
    GlobalOnly,
    GlobalWithOverride,
    ProjectOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SelectOption {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SettingDefinition {
    pub namespace: String,
    pub key: String,
    pub label: String,
    pub description: String,
    #[serde(rename = "type")]
    pub setting_type: SettingType,
    pub scope: SettingScope,
    pub default: JsonValue,
    #[serde(default)]
    pub options: Option<Vec<SelectOption>>,
    #[serde(default)]
    pub min: Option<f64>,
    #[serde(default)]
    pub max: Option<f64>,
}

pub fn core_setting_definitions() -> Vec<SettingDefinition> {
    vec![
        SettingDefinition {
            namespace: "core".to_string(),
            key: "editor_font_size".to_string(),
            label: "Editor Font Size".to_string(),
            description: "Base font size for the markdown editor in pixels".to_string(),
            setting_type: SettingType::Number,
            scope: SettingScope::GlobalWithOverride,
            default: serde_json::json!(14),
            options: None,
            min: Some(10.0),
            max: Some(36.0),
        },
        SettingDefinition {
            namespace: "core".to_string(),
            key: "line_wrapping".to_string(),
            label: "Line Wrapping".to_string(),
            description: "Soft wrap long lines to viewport width".to_string(),
            setting_type: SettingType::Boolean,
            scope: SettingScope::GlobalWithOverride,
            default: serde_json::json!(true),
            options: None,
            min: None,
            max: None,
        },
        SettingDefinition {
            namespace: "core".to_string(),
            key: "vim_mode".to_string(),
            label: "Vim Mode".to_string(),
            description: "Enable modal Vim keybindings in the editor".to_string(),
            setting_type: SettingType::Boolean,
            scope: SettingScope::GlobalOnly,
            default: serde_json::json!(false),
            options: None,
            min: None,
            max: None,
        },
        SettingDefinition {
            namespace: "core".to_string(),
            key: "git_auto_pull_interval".to_string(),
            label: "Git Auto-Pull Interval".to_string(),
            description: "Interval in seconds between automated Git pulls".to_string(),
            setting_type: SettingType::Number,
            scope: SettingScope::GlobalWithOverride,
            default: serde_json::json!(300),
            options: None,
            min: Some(10.0),
            max: Some(3600.0),
        },
        SettingDefinition {
            namespace: "core".to_string(),
            key: "default_note".to_string(),
            label: "Default Note".to_string(),
            description: "Initial note to open when this notebook is loaded".to_string(),
            setting_type: SettingType::String,
            scope: SettingScope::ProjectOnly,
            default: serde_json::json!(""),
            options: None,
            min: None,
            max: None,
        },
        SettingDefinition {
            namespace: "core".to_string(),
            key: "show_line_numbers".to_string(),
            label: "Show Line Numbers".to_string(),
            description: "Display line numbers in editor gutter".to_string(),
            setting_type: SettingType::Boolean,
            scope: SettingScope::GlobalWithOverride,
            default: serde_json::json!(false),
            options: None,
            min: None,
            max: None,
        },
        SettingDefinition {
            namespace: "mcp".to_string(),
            key: "enabled".to_string(),
            label: "Enable MCP Server".to_string(),
            description: "Enable the Model Context Protocol (MCP) server endpoint at /mcp".to_string(),
            setting_type: SettingType::Boolean,
            scope: SettingScope::GlobalOnly,
            default: serde_json::json!(true),
            options: None,
            min: None,
            max: None,
        },
        SettingDefinition {
            namespace: "mcp".to_string(),
            key: "read_only".to_string(),
            label: "Read-Only Mode".to_string(),
            description: "Disallow AI tools from creating or modifying notes".to_string(),
            setting_type: SettingType::Boolean,
            scope: SettingScope::GlobalOnly,
            default: serde_json::json!(false),
            options: None,
            min: None,
            max: None,
        },
        SettingDefinition {
            namespace: "mcp".to_string(),
            key: "default_notebook".to_string(),
            label: "Default Notebook".to_string(),
            description: "Default notebook ID to target when not specified by the MCP client".to_string(),
            setting_type: SettingType::String,
            scope: SettingScope::GlobalOnly,
            default: serde_json::json!(""),
            options: None,
            min: None,
            max: None,
        },
    ]
}

pub fn mcp_setting_definitions() -> Vec<SettingDefinition> {
    core_setting_definitions()
        .into_iter()
        .filter(|d| d.namespace == "mcp")
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServerConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
}

fn default_host() -> String {
    "127.0.0.1".to_string()
}

fn default_port() -> u16 {
    8080
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_port(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GitConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_remote")]
    pub remote: String,
    #[serde(default = "default_branch")]
    pub branch: String,
    #[serde(default = "default_auto_pull_interval")]
    pub auto_pull_interval_secs: u64,
}

fn default_remote() -> String {
    "origin".to_string()
}

fn default_branch() -> String {
    "main".to_string()
}

fn default_auto_pull_interval() -> u64 {
    300
}

impl Default for GitConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            remote: default_remote(),
            branch: default_branch(),
            auto_pull_interval_secs: default_auto_pull_interval(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NotebookConfig {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    #[serde(default)]
    pub git: Option<GitConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct GlobalConfig {
    #[serde(default)]
    pub server: ServerConfig,
    #[serde(default)]
    pub notebooks: Vec<NotebookConfig>,
    #[serde(default)]
    pub settings: HashMap<String, HashMap<String, JsonValue>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct VaultLocalConfig {
    pub name: Option<String>,
    pub git: Option<GitConfig>,
    pub default_note: Option<String>,
    #[serde(default)]
    pub settings: HashMap<String, HashMap<String, JsonValue>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResolvedNotebook {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    pub git: GitConfig,
    pub default_note: Option<String>,
}

pub struct ConfigManager {
    config_dir: PathBuf,
}

impl ConfigManager {
    pub fn new(custom_dir: Option<PathBuf>) -> Result<Self> {
        let config_dir = match custom_dir {
            Some(dir) => dir,
            None => Self::resolve_default_config_dir(
                std::env::var("NEWTBOOK_CONFIG_DIR").ok().as_deref(),
                Path::new("/data/config"),
                dirs::config_dir(),
            )?,
        };
        Ok(Self { config_dir })
    }

    fn resolve_default_config_dir(
        env_override: Option<&str>,
        docker_config_dir: &Path,
        user_config_base: Option<PathBuf>,
    ) -> Result<PathBuf> {
        if let Some(val) = env_override.map(str::trim).filter(|v| !v.is_empty()) {
            return Ok(PathBuf::from(val));
        }
        let legacy_has_config = user_config_base
            .as_ref()
            .map(|base| base.join("newtbook").join("config.yaml").exists())
            .unwrap_or(false);
        if docker_config_dir.exists()
            && (!legacy_has_config || docker_config_dir.join("config.yaml").exists())
        {
            return Ok(docker_config_dir.to_path_buf());
        }
        let base = user_config_base.context("Failed to locate user config directory")?;
        Ok(base.join("newtbook"))
    }

    pub fn config_path(&self) -> PathBuf {
        self.config_dir.join("config.yaml")
    }

    pub fn plugins_dir(&self) -> PathBuf {
        self.config_dir.join("plugins")
    }

    pub fn load_or_init(&self) -> Result<GlobalConfig> {
        let path = self.config_path();
        let mut config: GlobalConfig = if !path.exists() {
            std::fs::create_dir_all(&self.config_dir)
                .with_context(|| format!("Failed to create config directory at {:?}", self.config_dir))?;
            let default_cfg = GlobalConfig::default();
            let yaml = serde_yaml::to_string(&default_cfg)?;
            std::fs::write(&path, yaml)
                .with_context(|| format!("Failed to write default config to {:?}", path))?;
            default_cfg
        } else {
            let content = std::fs::read_to_string(&path)
                .with_context(|| format!("Failed to read config from {:?}", path))?;
            serde_yaml::from_str(&content)
                .with_context(|| format!("Failed to parse YAML config from {:?}", path))?
        };

        let docker_data = PathBuf::from("/data/notebooks");
        if docker_data.exists() {
            let showcase_vault = docker_data.join("Showcase");
            if showcase_vault.exists()
                && !config
                    .notebooks
                    .iter()
                    .any(|nb| nb.id == "showcase" || nb.path == showcase_vault)
            {
                config.notebooks.insert(
                    0,
                    NotebookConfig {
                        id: "showcase".to_string(),
                        name: "Newtbook Showcase".to_string(),
                        path: showcase_vault,
                        git: None,
                    },
                );
                let _ = std::fs::write(&path, serde_yaml::to_string(&config).unwrap_or_default());
            }

            if config.notebooks.is_empty() {
                let default_vault = docker_data.join("Default");
                let _ = std::fs::create_dir_all(&default_vault);
                let welcome_note = default_vault.join("Welcome.md");
                if !welcome_note.exists() {
                    let _ = std::fs::write(
                        &welcome_note,
                        "# Welcome to Newtbook 🦎\n\nYour self-hosted, Obsidian-compatible notebook server.\n\n- Create notes with `+ Note`\n- Use `[[Wikilinks]]` to connect notes\n- Edit YAML frontmatter seamlessly\n- Synchronize across machines with Git\n",
                    );
                }
                config.notebooks.push(NotebookConfig {
                    id: "default".to_string(),
                    name: "Default".to_string(),
                    path: default_vault,
                    git: None,
                });
                let _ = std::fs::write(&path, serde_yaml::to_string(&config).unwrap_or_default());
            }
        }

        Ok(config)
    }

    pub fn resolve_notebook(&self, notebook: &NotebookConfig) -> ResolvedNotebook {
        let mut resolved_name = notebook.name.clone();
        let mut resolved_git = notebook.git.clone().unwrap_or_default();
        let mut default_note = None;

        let vault_config_path = notebook.path.join(".newtbook").join("config.yaml");
        if vault_config_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&vault_config_path) {
                if let Ok(local) = serde_yaml::from_str::<VaultLocalConfig>(&content) {
                    if let Some(name) = local.name {
                        resolved_name = name;
                    }
                    if let Some(git) = local.git {
                        resolved_git = git;
                    }
                    default_note = local.default_note;
                }
            }
        }

        ResolvedNotebook {
            id: notebook.id.clone(),
            name: resolved_name,
            path: notebook.path.clone(),
            git: resolved_git,
            default_note,
        }
    }

    pub fn load_vault_config(&self, vault_path: &Path) -> Option<VaultLocalConfig> {
        let vault_config_path = vault_path.join(".newtbook").join("config.yaml");
        if vault_config_path.exists() {
            if let Ok(content) = std::fs::read_to_string(&vault_config_path) {
                if let Ok(local) = serde_yaml::from_str::<VaultLocalConfig>(&content) {
                    return Some(local);
                }
            }
        }
        None
    }

    pub fn evaluate_setting(
        &self,
        def: &SettingDefinition,
        global_config: &GlobalConfig,
        vault_config: Option<&VaultLocalConfig>,
    ) -> JsonValue {
        match def.scope {
            SettingScope::GlobalOnly => global_config
                .settings
                .get(&def.namespace)
                .and_then(|ns| ns.get(&def.key))
                .cloned()
                .unwrap_or_else(|| def.default.clone()),
            SettingScope::ProjectOnly => vault_config
                .and_then(|vc| vc.settings.get(&def.namespace))
                .and_then(|ns| ns.get(&def.key))
                .cloned()
                .unwrap_or_else(|| def.default.clone()),
            SettingScope::GlobalWithOverride => {
                if let Some(val) = vault_config
                    .and_then(|vc| vc.settings.get(&def.namespace))
                    .and_then(|ns| ns.get(&def.key))
                {
                    val.clone()
                } else {
                    global_config
                        .settings
                        .get(&def.namespace)
                        .and_then(|ns| ns.get(&def.key))
                        .cloned()
                        .unwrap_or_else(|| def.default.clone())
                }
            }
        }
    }

    pub fn evaluate_all_settings(
        &self,
        definitions: &[SettingDefinition],
        global_config: &GlobalConfig,
        vault_config: Option<&VaultLocalConfig>,
    ) -> HashMap<String, HashMap<String, JsonValue>> {
        let mut evaluated: HashMap<String, HashMap<String, JsonValue>> = HashMap::new();
        for def in definitions {
            let val = self.evaluate_setting(def, global_config, vault_config);
            evaluated
                .entry(def.namespace.clone())
                .or_default()
                .insert(def.key.clone(), val);
        }
        evaluated
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_load_or_init_creates_default_config() {
        let tmp = tempdir().unwrap();
        let manager = ConfigManager::new(Some(tmp.path().to_path_buf())).unwrap();

        assert!(!manager.config_path().exists());
        let config = manager.load_or_init().unwrap();
        assert!(manager.config_path().exists());
        assert_eq!(config.server.port, 8080);
        assert_eq!(config.server.host, "127.0.0.1");
        assert!(config.notebooks.is_empty());
    }

    #[test]
    fn test_resolve_notebook_with_vault_overrides() {
        let tmp = tempdir().unwrap();
        let manager = ConfigManager::new(Some(tmp.path().to_path_buf())).unwrap();

        let vault_dir = tmp.path().join("my-vault");
        let newtbook_meta = vault_dir.join(".newtbook");
        std::fs::create_dir_all(&newtbook_meta).unwrap();

        let vault_config = VaultLocalConfig {
            name: Some("Overridden Vault Name".to_string()),
            git: Some(GitConfig {
                enabled: true,
                remote: "upstream".to_string(),
                branch: "trunk".to_string(),
                auto_pull_interval_secs: 120,
            }),
            default_note: Some("Index.md".to_string()),
            settings: HashMap::new(),
        };
        let yaml = serde_yaml::to_string(&vault_config).unwrap();
        std::fs::write(newtbook_meta.join("config.yaml"), yaml).unwrap();

        let base_nb = NotebookConfig {
            id: "v1".to_string(),
            name: "Default Name".to_string(),
            path: vault_dir.clone(),
            git: None,
        };

        let resolved = manager.resolve_notebook(&base_nb);
        assert_eq!(resolved.name, "Overridden Vault Name");
        assert!(resolved.git.enabled);
        assert_eq!(resolved.git.remote, "upstream");
        assert_eq!(resolved.git.branch, "trunk");
        assert_eq!(resolved.git.auto_pull_interval_secs, 120);
        assert_eq!(resolved.default_note, Some("Index.md".to_string()));
    }

    #[test]
    fn test_core_setting_definitions_and_defaults() {
        let defs = core_setting_definitions();
        assert!(defs.len() >= 6);
        let font_size = defs.iter().find(|d| d.key == "editor_font_size").unwrap();
        assert_eq!(font_size.setting_type, SettingType::Number);
        assert_eq!(font_size.scope, SettingScope::GlobalWithOverride);
        assert_eq!(font_size.default, serde_json::json!(14));
        assert_eq!(font_size.namespace, "core");

        let vim_mode = defs.iter().find(|d| d.key == "vim_mode").unwrap();
        assert_eq!(vim_mode.scope, SettingScope::GlobalOnly);
        assert_eq!(vim_mode.default, serde_json::json!(false));

        let default_note = defs.iter().find(|d| d.key == "default_note").unwrap();
        assert_eq!(default_note.scope, SettingScope::ProjectOnly);
    }

    #[test]
    fn test_scoped_settings_resolution() {
        let tmp = tempdir().unwrap();
        let manager = ConfigManager::new(Some(tmp.path().to_path_buf())).unwrap();

        let mut global_cfg = GlobalConfig::default();
        let mut core_global = HashMap::new();
        core_global.insert("editor_font_size".to_string(), serde_json::json!(18));
        core_global.insert("vim_mode".to_string(), serde_json::json!(true));
        global_cfg.settings.insert("core".to_string(), core_global);

        let mut vault_cfg = VaultLocalConfig::default();
        let mut core_vault = HashMap::new();
        core_vault.insert("editor_font_size".to_string(), serde_json::json!(22)); // override
        core_vault.insert("vim_mode".to_string(), serde_json::json!(false)); // should be ignored (global_only)
        core_vault.insert("default_note".to_string(), serde_json::json!("Start.md")); // project_only
        vault_cfg.settings.insert("core".to_string(), core_vault);

        let defs = core_setting_definitions();
        let evaluated = manager.evaluate_all_settings(&defs, &global_cfg, Some(&vault_cfg));

        // 1. global_with_override: project override (22) should take precedence over global (18)
        assert_eq!(evaluated["core"]["editor_font_size"], serde_json::json!(22));

        // 2. global_only: project value must be ignored, returning global value (true)
        assert_eq!(evaluated["core"]["vim_mode"], serde_json::json!(true));

        // 3. project_only: returns vault value ("Start.md")
        assert_eq!(evaluated["core"]["default_note"], serde_json::json!("Start.md"));

        // 4. global_with_override without vault override falls back to global or default
        assert_eq!(evaluated["core"]["line_wrapping"], serde_json::json!(true));

        // 5. Without vault_config, global_with_override uses global (18)
        let eval_global_only = manager.evaluate_all_settings(&defs, &global_cfg, None);
        assert_eq!(eval_global_only["core"]["editor_font_size"], serde_json::json!(18));
        assert_eq!(eval_global_only["core"]["default_note"], serde_json::json!("")); // default
    }

    #[test]
    fn test_mcp_setting_definitions() {
        let defs = mcp_setting_definitions();
        assert_eq!(defs.len(), 3);

        let enabled = defs.iter().find(|d| d.key == "enabled").unwrap();
        assert_eq!(enabled.namespace, "mcp");
        assert_eq!(enabled.setting_type, SettingType::Boolean);
        assert_eq!(enabled.scope, SettingScope::GlobalOnly);
        assert_eq!(enabled.default, serde_json::json!(true));

        let read_only = defs.iter().find(|d| d.key == "read_only").unwrap();
        assert_eq!(read_only.namespace, "mcp");
        assert_eq!(read_only.setting_type, SettingType::Boolean);
        assert_eq!(read_only.scope, SettingScope::GlobalOnly);
        assert_eq!(read_only.default, serde_json::json!(false));

        let default_nb = defs.iter().find(|d| d.key == "default_notebook").unwrap();
        assert_eq!(default_nb.namespace, "mcp");
        assert_eq!(default_nb.setting_type, SettingType::String);
        assert_eq!(default_nb.scope, SettingScope::GlobalOnly);
        assert_eq!(default_nb.default, serde_json::json!(""));
    }

    #[test]
    fn test_resolve_default_config_dir_precedence() {
        let tmp = tempdir().unwrap();
        let docker_cfg = tmp.path().join("data_config");
        let user_base = tmp.path().join("user_cfg");

        // 1. Falls back to <user_base>/newtbook when neither env override nor /data/config exists
        let resolved = ConfigManager::resolve_default_config_dir(
            None,
            &docker_cfg,
            Some(user_base.clone()),
        )
        .unwrap();
        assert_eq!(resolved, user_base.join("newtbook"));

        // 2. Uses /data/config when mounted directory exists
        std::fs::create_dir_all(&docker_cfg).unwrap();
        let resolved = ConfigManager::resolve_default_config_dir(
            None,
            &docker_cfg,
            Some(user_base.clone()),
        )
        .unwrap();
        assert_eq!(resolved, docker_cfg);

        // 3. NEWTBOOK_CONFIG_DIR overrides both /data/config and user config base
        let env_dir = tmp.path().join("custom_env_cfg");
        let resolved = ConfigManager::resolve_default_config_dir(
            Some(env_dir.to_str().unwrap()),
            &docker_cfg,
            Some(user_base.clone()),
        )
        .unwrap();
        assert_eq!(resolved, env_dir);
    }
}

