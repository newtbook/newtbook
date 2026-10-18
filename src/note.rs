use std::collections::BTreeSet;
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
    #[serde(default)]
    pub tags: Vec<String>,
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

/// Extracts tags from YAML frontmatter (supports `tags` or `tag`, as list or comma-separated string).
pub fn extract_frontmatter_tags(fm_yaml: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(fm_yaml) else {
        return tags;
    };

    if let serde_yaml::Value::Mapping(map) = val {
        for (k, v) in map {
            let Some(key_str) = k.as_str() else { continue };
            let key_lower = key_str.to_lowercase();
            if key_lower == "tags" || key_lower == "tag" {
                match v {
                    serde_yaml::Value::Sequence(seq) => {
                        for item in seq {
                            if let Some(s) = item.as_str() {
                                let clean = s.trim().trim_start_matches('#').trim_matches('/').to_lowercase();
                                if !clean.is_empty() {
                                    tags.push(clean);
                                }
                            } else if let Some(n) = item.as_i64() {
                                tags.push(n.to_string());
                            }
                        }
                    }
                    serde_yaml::Value::String(s) => {
                        for part in s.split(',') {
                            let clean = part.trim().trim_start_matches('#').trim_matches('/').to_lowercase();
                            if !clean.is_empty() {
                                tags.push(clean);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    tags
}

/// Extracts inline `#tag` tokens from Markdown body, ignoring code blocks and headings.
pub fn extract_body_tags(body: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let mut in_code_block = false;

    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            in_code_block = !in_code_block;
            continue;
        }
        if in_code_block {
            continue;
        }

        // Skip markdown headings (# Heading, ## Heading, etc.)
        let trimmed_start = line.trim_start();
        let hash_count = trimmed_start.chars().take_while(|&c| c == '#').count();
        let is_heading = hash_count >= 1 && hash_count <= 6 && {
            let after = &trimmed_start[hash_count..];
            after.starts_with(' ') || after.starts_with('\t') || after.is_empty()
        };
        if is_heading {
            continue;
        }

        // Remove inline code spans `code`
        let mut line_buf = String::new();
        let mut in_inline_code = false;
        for ch in line.chars() {
            if ch == '`' {
                in_inline_code = !in_inline_code;
                continue;
            }
            if !in_inline_code {
                line_buf.push(ch);
            }
        }

        // Scan for #tag in line_buf
        let chars: Vec<char> = line_buf.chars().collect();
        let len = chars.len();
        let mut i = 0;
        while i < len {
            if chars[i] == '#' {
                // Check if preceding char is allowed before a tag
                let valid_prefix = if i == 0 {
                    true
                } else {
                    let prev = chars[i - 1];
                    prev.is_whitespace()
                        || prev == '('
                        || prev == '['
                        || prev == '{'
                        || prev == '"'
                        || prev == '\''
                        || prev == ','
                        || prev == ';'
                        || prev == ':'
                };

                if valid_prefix && i + 1 < len {
                    let start = i + 1;
                    let mut end = start;
                    let mut has_letter = false;
                    while end < len {
                        let c = chars[end];
                        if c.is_alphanumeric() || c == '_' || c == '-' || c == '/' {
                            if c.is_alphabetic() {
                                has_letter = true;
                            }
                            end += 1;
                        } else {
                            break;
                        }
                    }

                    // Tags require at least one non-digit letter and non-empty
                    if end > start && has_letter {
                        let tag_str: String = chars[start..end].iter().collect();
                        let clean_tag = tag_str.trim_matches('/').to_lowercase();
                        if !clean_tag.is_empty() {
                            tags.push(clean_tag);
                        }
                        i = end;
                        continue;
                    }
                }
            }
            i += 1;
        }
    }

    tags
}

/// Extracts all unique tags from full note content (frontmatter + body), sorted alphabetically.
pub fn extract_tags_from_content(content: &str) -> Vec<String> {
    let (frontmatter, body) = split_frontmatter(content);
    let mut set = BTreeSet::new();

    if let Some(fm) = frontmatter {
        for t in extract_frontmatter_tags(&fm) {
            set.insert(t);
        }
    }

    for t in extract_body_tags(&body) {
        set.insert(t);
    }

    set.into_iter().collect()
}

/// Extracts the display title from note content, falling back to the filename without `.md`.
pub fn extract_title_from_content(content: &str, fallback_filename: &str) -> String {
    let (frontmatter, _) = split_frontmatter(content);
    if let Some(fm) = frontmatter {
        if let Ok(val) = serde_yaml::from_str::<serde_yaml::Value>(&fm) {
            if let Some(map) = val.as_mapping() {
                if let Some(title_val) = map.get(&serde_yaml::Value::String("title".to_string())) {
                    if let Some(t_str) = title_val.as_str() {
                        let trimmed = t_str.trim();
                        if !trimmed.is_empty() {
                            return trimmed.to_string();
                        }
                    }
                }
            }
        }
    }
    fallback_filename.trim_end_matches(".md").to_string()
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

    let tags = extract_tags_from_content(&content);

    Ok(NoteDetail {
        path: rel_path.to_string(),
        content,
        frontmatter_yaml,
        body,
        created_at,
        updated_at,
        tags,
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

    #[test]
    fn test_extract_frontmatter_tags() {
        let yaml_list = "tags:\n  - Rust\n  - '#web'\n  - nested/tag\n";
        let tags = extract_frontmatter_tags(yaml_list);
        assert_eq!(tags, vec!["rust", "web", "nested/tag"]);

        let yaml_string = "tags: alpha, beta, gamma\n";
        let tags = extract_frontmatter_tags(yaml_string);
        assert_eq!(tags, vec!["alpha", "beta", "gamma"]);

        let yaml_singular = "tag: SingleTag\n";
        let tags = extract_frontmatter_tags(yaml_singular);
        assert_eq!(tags, vec!["singletag"]);
    }

    #[test]
    fn test_extract_body_tags_and_exclusions() {
        let body = r#"# Heading 1 (must be excluded)
## Heading 2 (must be excluded)

Here is some regular text with an inline #tag and another #nested/subtag.
Also parenthesis (#paren-tag) and brackets [#bracket-tag].

```python
# this is a comment inside code block and should not be a tag
def func():
    pass
```

Inline code `#inline_code_tag` must also be excluded.
Color hex codes like #123 should be excluded.

Final paragraph with #important-update.
"#;
        let tags = extract_body_tags(body);
        assert_eq!(
            tags,
            vec![
                "tag",
                "nested/subtag",
                "paren-tag",
                "bracket-tag",
                "important-update"
            ]
        );
    }

    #[test]
    fn test_extract_tags_combined_and_deduplicated() {
        let content = r#"---
title: Note Title
tags:
  - shared
  - frontmatter-only
---
# Heading
This note shares a #shared tag and has an inline #body-only tag.
"#;
        let tags = extract_tags_from_content(content);
        assert_eq!(tags, vec!["body-only", "frontmatter-only", "shared"]);

        let title = extract_title_from_content(content, "MyNote.md");
        assert_eq!(title, "Note Title");

        let fallback_title = extract_title_from_content("# No FM", "Fallback.md");
        assert_eq!(fallback_title, "Fallback");
    }
}
