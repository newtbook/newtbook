use std::path::Path;
use serde::{Deserialize, Serialize};
use crate::vault::{resolve_safe_path, VaultError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NotePayload {
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NoteDetail {
    pub path: String,
    pub content: String,
    pub frontmatter_yaml: Option<String>,
    pub body: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenamePayload {
    pub old_path: String,
    pub new_path: String,
}

/// Parses standard YAML frontmatter if present at the start of the note.
/// Frontmatter starts with `---\n` and ends with `\n---\n`.
pub fn split_frontmatter(content: &str) -> (Option<String>, String) {
    let trimmed = content.trim_start();
    if !trimmed.starts_with("---") {
        return (None, content.to_string());
    }

    // Find the end marker
    let after_start = &trimmed[3..];
    if let Some(start_idx) = after_start.find('\n') {
        let remainder = &after_start[start_idx + 1..];
        if let Some(end_idx) = remainder.find("\n---") {
            let yaml_str = &remainder[..end_idx].trim();
            let body_start = end_idx + 4;
            let body = remainder[body_start..].trim_start_matches(|c| c == '\r' || c == '\n');
            return (Some(yaml_str.to_string()), body.to_string());
        }
    }

    (None, content.to_string())
}

pub fn read_note<P: AsRef<Path>>(vault_root: P, rel_path: &str) -> Result<NoteDetail, VaultError> {
    let abs_path = resolve_safe_path(vault_root, rel_path)?;
    if !abs_path.is_file() {
        return Err(VaultError::NotFound(rel_path.to_string()));
    }

    let content = std::fs::read_to_string(&abs_path)?;
    let (frontmatter_yaml, body) = split_frontmatter(&content);

    let meta = std::fs::metadata(&abs_path).ok();
    let modified_time = meta.as_ref().and_then(|m| m.modified().ok());
    let created_time = meta.as_ref().and_then(|m| m.created().ok()).or(modified_time);

    let updated_at = modified_time.map(|t| {
        let dt: chrono::DateTime<chrono::Utc> = t.into();
        dt.format("%Y-%m-%d %H:%M").to_string()
    });

    let created_at = created_time.map(|t| {
        let dt: chrono::DateTime<chrono::Utc> = t.into();
        dt.format("%Y-%m-%d %H:%M").to_string()
    });

    Ok(NoteDetail {
        path: rel_path.to_string(),
        content,
        frontmatter_yaml,
        body,
        created_at,
        updated_at,
    })
}

pub fn write_note<P: AsRef<Path>>(
    vault_root: P,
    rel_path: &str,
    content: &str,
) -> Result<(), VaultError> {
    let abs_path = resolve_safe_path(vault_root, rel_path)?;
    if let Some(parent) = abs_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&abs_path, content)?;
    Ok(())
}

pub fn delete_note<P: AsRef<Path>>(vault_root: P, rel_path: &str) -> Result<(), VaultError> {
    let abs_path = resolve_safe_path(vault_root, rel_path)?;
    if !abs_path.exists() {
        return Err(VaultError::NotFound(rel_path.to_string()));
    }
    if abs_path.is_dir() {
        std::fs::remove_dir_all(&abs_path)?;
    } else {
        std::fs::remove_file(&abs_path)?;
    }
    Ok(())
}

pub fn rename_note<P: AsRef<Path>>(
    vault_root: P,
    old_rel_path: &str,
    new_rel_path: &str,
) -> Result<(), VaultError> {
    let old_abs = resolve_safe_path(vault_root.as_ref(), old_rel_path)?;
    let new_abs = resolve_safe_path(vault_root.as_ref(), new_rel_path)?;

    if !old_abs.exists() {
        return Err(VaultError::NotFound(old_rel_path.to_string()));
    }
    if let Some(parent) = new_abs.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::rename(&old_abs, &new_abs)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_note_crud_and_frontmatter_preservation() {
        let tmp = tempdir().unwrap();
        let root = tmp.path();

        let initial_content = "---\ntitle: Test Note\ntags:\n  - project\n  - rust\n---\n# Main Heading\n\nSome body paragraph with [[wikilink]].\n";
        
        // Write note
        write_note(root, "Notes/Project.md", initial_content).unwrap();
        assert!(root.join("Notes").join("Project.md").exists());

        // Read note
        let note = read_note(root, "Notes/Project.md").unwrap();
        assert_eq!(note.path, "Notes/Project.md");
        assert_eq!(note.content, initial_content);
        assert!(note.frontmatter_yaml.is_some());
        assert!(note.frontmatter_yaml.unwrap().contains("title: Test Note"));
        assert!(note.body.starts_with("# Main Heading"));

        // Rename note
        rename_note(root, "Notes/Project.md", "Archive/Project_v1.md").unwrap();
        assert!(!root.join("Notes").join("Project.md").exists());
        assert!(root.join("Archive").join("Project_v1.md").exists());

        // Delete note
        delete_note(root, "Archive/Project_v1.md").unwrap();
        assert!(!root.join("Archive").join("Project_v1.md").exists());
    }

    #[test]
    fn test_split_frontmatter_without_frontmatter() {
        let text = "# Just Markdown\nNo frontmatter here.";
        let (fm, body) = split_frontmatter(text);
        assert!(fm.is_none());
        assert_eq!(body, text);
    }
}
