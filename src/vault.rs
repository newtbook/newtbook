use std::collections::BTreeMap;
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
pub struct TagNoteRef {
    pub path: String,
    pub title: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TagSummary {
    pub tag: String,
    pub count: usize,
    pub notes: Vec<TagNoteRef>,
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

/// Recursively scans all `.md` notes in the vault and builds an aggregated tag index.
pub fn build_tag_index<P: AsRef<Path>>(vault_root: P) -> Result<Vec<TagSummary>, VaultError> {
    fn scan_notes(
        root: &Path,
        current_dir: &Path,
        tag_map: &mut BTreeMap<String, Vec<TagNoteRef>>,
    ) -> Result<(), VaultError> {
        if !current_dir.is_dir() {
            return Ok(());
        }

        let mut entries = Vec::new();
        for entry in std::fs::read_dir(current_dir)? {
            let entry = entry?;
            entries.push(entry);
        }

        // Sort entries deterministically
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let file_name = entry.file_name();
            let name_str = file_name.to_string_lossy();

            if is_protected_segment(&name_str) || name_str.starts_with('.') {
                continue;
            }

            let path = entry.path();
            let file_type = entry.file_type()?;

            if file_type.is_dir() {
                scan_notes(root, &path, tag_map)?;
            } else if file_type.is_file() && name_str.ends_with(".md") {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    let tags = crate::note::extract_tags_from_content(&content);
                    if !tags.is_empty() {
                        let rel_path = path
                            .strip_prefix(root)
                            .map(|p| p.to_string_lossy().replace('\\', "/"))
                            .unwrap_or_else(|_| name_str.to_string());
                        let title = crate::note::extract_title_from_content(&content, &name_str);
                        let note_ref = TagNoteRef {
                            path: rel_path,
                            title,
                            tags: tags.clone(),
                        };

                        for tag in tags {
                            tag_map.entry(tag).or_default().push(note_ref.clone());
                        }
                    }
                }
            }
        }

        Ok(())
    }

    let mut tag_map = BTreeMap::new();
    scan_notes(vault_root.as_ref(), vault_root.as_ref(), &mut tag_map)?;

    let mut summaries = Vec::new();
    for (tag, mut notes) in tag_map {
        notes.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        summaries.push(TagSummary {
            count: notes.len(),
            tag,
            notes,
        });
    }

    Ok(summaries)
}

/// Enumerates all markdown notes in a vault, extracting relative path, display title, and tags.
pub fn list_vault_notes<P: AsRef<Path>>(vault_root: P) -> Result<Vec<TagNoteRef>, VaultError> {
    fn scan(root: &Path, current_dir: &Path, notes: &mut Vec<TagNoteRef>) -> Result<(), VaultError> {
        if !current_dir.is_dir() {
            return Ok(());
        }

        let mut entries = Vec::new();
        for entry in std::fs::read_dir(current_dir)? {
            entries.push(entry?);
        }
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let file_name = entry.file_name();
            let name_str = file_name.to_string_lossy();

            if is_protected_segment(&name_str) || name_str.starts_with('.') {
                continue;
            }

            let path = entry.path();
            let file_type = entry.file_type()?;

            if file_type.is_dir() {
                scan(root, &path, notes)?;
            } else if file_type.is_file() && name_str.ends_with(".md") {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    let tags = crate::note::extract_tags_from_content(&content);
                    let rel_path = path
                        .strip_prefix(root)
                        .map(|p| p.to_string_lossy().replace('\\', "/"))
                        .unwrap_or_else(|_| name_str.to_string());
                    let title = crate::note::extract_title_from_content(&content, &name_str);
                    notes.push(TagNoteRef {
                        path: rel_path,
                        title,
                        tags,
                    });
                }
            }
        }
        Ok(())
    }

    let mut notes = Vec::new();
    scan(vault_root.as_ref(), vault_root.as_ref(), &mut notes)?;
    notes.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(notes)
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

    #[test]
    fn test_build_tag_index() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();

        let note1 = "---\ntitle: Project Alpha\ntags:\n  - project\n  - rust\n---\nSome text with #guide.";
        let note2 = "---\ntitle: Project Beta\ntags: project, web\n---\nMore notes #rust.";
        let note3 = "# No Tags Here\nJust plain notes.";

        std::fs::create_dir_all(root.join("Work")).unwrap();
        std::fs::write(root.join("Work").join("Alpha.md"), note1).unwrap();
        std::fs::write(root.join("Beta.md"), note2).unwrap();
        std::fs::write(root.join("Untagged.md"), note3).unwrap();

        let index = build_tag_index(root).unwrap();

        let tags: Vec<&str> = index.iter().map(|s| s.tag.as_str()).collect();
        assert_eq!(tags, vec!["guide", "project", "rust", "web"]);

        let project_summary = index.iter().find(|s| s.tag == "project").unwrap();
        assert_eq!(project_summary.count, 2);
        assert_eq!(project_summary.notes.len(), 2);
        let project_paths: Vec<&str> = project_summary.notes.iter().map(|n| n.path.as_str()).collect();
        assert!(project_paths.contains(&"Work/Alpha.md"));
        assert!(project_paths.contains(&"Beta.md"));

        let rust_summary = index.iter().find(|s| s.tag == "rust").unwrap();
        assert_eq!(rust_summary.count, 2);

        let guide_summary = index.iter().find(|s| s.tag == "guide").unwrap();
        assert_eq!(guide_summary.count, 1);
        assert_eq!(guide_summary.notes[0].title, "Project Alpha");
    }
}
