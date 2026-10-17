use std::path::{Component, Path, PathBuf};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum VaultError {
    #[error("Path traversal outside vault is forbidden: {0}")]
    PathTraversal(String),
    #[error("Target path is protected and cannot be modified: {0}")]
    ProtectedPath(String),
    #[error("File not found: {0}")]
    NotFound(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileNode {
    pub name: String,
    pub path: String, // Vault-relative forward-slash path
    pub is_dir: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<FileNode>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

pub fn is_protected_segment(segment: &str) -> bool {
    matches!(segment, ".obsidian" | ".trash" | ".git" | ".newtbook")
}

pub fn is_protected_path<P: AsRef<Path>>(rel_path: P) -> bool {
    for component in rel_path.as_ref().components() {
        if let Component::Normal(os_str) = component {
            if let Some(s) = os_str.to_str() {
                if is_protected_segment(s) {
                    return true;
                }
            }
        }
    }
    false
}

pub fn resolve_safe_path<P: AsRef<Path>>(vault_root: P, rel_path: &str) -> Result<PathBuf, VaultError> {
    let rel = Path::new(rel_path);

    // Check for path traversal components
    for component in rel.components() {
        match component {
            Component::ParentDir => return Err(VaultError::PathTraversal(rel_path.to_string())),
            Component::RootDir | Component::Prefix(_) => {
                return Err(VaultError::PathTraversal(rel_path.to_string()))
            }
            Component::Normal(os_str) => {
                if let Some(s) = os_str.to_str() {
                    if is_protected_segment(s) {
                        return Err(VaultError::ProtectedPath(rel_path.to_string()));
                    }
                }
            }
            Component::CurDir => continue,
        }
    }

    let joined = vault_root.as_ref().join(rel);
    Ok(joined)
}

pub fn build_file_tree<P: AsRef<Path>>(vault_root: P) -> Result<Vec<FileNode>, VaultError> {
    fn scan_dir(root: &Path, current_dir: &Path) -> Result<Vec<FileNode>, VaultError> {
        let mut nodes = Vec::new();
        if !current_dir.is_dir() {
            return Ok(nodes);
        }

        let mut entries = Vec::new();
        for entry in std::fs::read_dir(current_dir)? {
            let entry = entry?;
            entries.push(entry);
        }

        // Sort: directories first, then alphabetical
        entries.sort_by_key(|e| {
            let is_file = e.file_type().map(|t| t.is_file()).unwrap_or(false);
            (is_file, e.file_name())
        });

        for entry in entries {
            let file_name = entry.file_name();
            let name_str = file_name.to_string_lossy();

            // Skip protected internal directories and hidden files
            if is_protected_segment(&name_str) || name_str.starts_with('.') {
                continue;
            }

            let path = entry.path();
            let rel_path = path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| name_str.to_string());

            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                let children = scan_dir(root, &path)?;
                nodes.push(FileNode {
                    name: name_str.to_string(),
                    path: rel_path,
                    is_dir: true,
                    children: Some(children),
                    size: None,
                });
            } else if file_type.is_file() {
                let size = entry.metadata().map(|m| m.len()).ok();
                nodes.push(FileNode {
                    name: name_str.to_string(),
                    path: rel_path,
                    is_dir: false,
                    children: None,
                    size,
                });
            }
        }

        Ok(nodes)
    }

    scan_dir(vault_root.as_ref(), vault_root.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_vault_tree_excludes_obsidian_and_protected() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();

        // Create normal notes and folders
        std::fs::create_dir_all(root.join("Projects")).unwrap();
        std::fs::write(root.join("Projects").join("ProjectA.md"), "# Project A").unwrap();
        std::fs::write(root.join("Welcome.md"), "# Welcome").unwrap();

        // Create Obsidian metadata and trash
        std::fs::create_dir_all(root.join(".obsidian")).unwrap();
        std::fs::write(root.join(".obsidian").join("app.json"), "{}").unwrap();
        std::fs::create_dir_all(root.join(".trash")).unwrap();
        std::fs::write(root.join(".trash").join("old.md"), "deleted").unwrap();
        std::fs::create_dir_all(root.join(".git")).unwrap();

        let tree = build_file_tree(root).unwrap();

        // Check that .obsidian, .trash, .git are excluded
        let names: Vec<&str> = tree.iter().map(|n| n.name.as_str()).collect();
        assert!(names.contains(&"Projects"));
        assert!(names.contains(&"Welcome.md"));
        assert!(!names.contains(&".obsidian"));
        assert!(!names.contains(&".trash"));
        assert!(!names.contains(&".git"));

        let projects_dir = tree.iter().find(|n| n.name == "Projects").unwrap();
        assert!(projects_dir.is_dir);
        let proj_children = projects_dir.children.as_ref().unwrap();
        assert_eq!(proj_children.len(), 1);
        assert_eq!(proj_children[0].name, "ProjectA.md");
        assert_eq!(proj_children[0].path, "Projects/ProjectA.md");
    }

    #[test]
    fn test_resolve_safe_path_protects_internal_folders() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();

        // Traversal attempts
        assert!(matches!(
            resolve_safe_path(root, "../outside.md"),
            Err(VaultError::PathTraversal(_))
        ));
        assert!(matches!(
            resolve_safe_path(root, "folder/../../outside.md"),
            Err(VaultError::PathTraversal(_))
        ));

        // Protected internal directories
        assert!(matches!(
            resolve_safe_path(root, ".obsidian/workspace.json"),
            Err(VaultError::ProtectedPath(_))
        ));
        assert!(matches!(
            resolve_safe_path(root, "notes/.trash/secret.md"),
            Err(VaultError::ProtectedPath(_))
        ));

        // Valid safe note path
        let safe = resolve_safe_path(root, "Daily/2026-10-17.md").unwrap();
        assert_eq!(safe, root.join("Daily").join("2026-10-17.md"));
    }
}
