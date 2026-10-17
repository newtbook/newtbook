---
title: Frontmatter & Note Properties
tags:
  - metadata
  - frontmatter
  - properties
  - organization
aliases:
  - Note Properties
  - Metadata Guide
author: Newtbook Team
date: 2026-10-17
status: active
version: 1.0.0
---

# Frontmatter & Document Metadata

Every note in Newtbook can include an optional **YAML frontmatter block** at the top of the file enclosed between triple hyphens (`---`).

---

## Interactive Frontmatter Panel

Notice the panel displayed directly above this note editor!
Newtbook provides dedicated, Obsidian-compatible frontmatter management:
- **Title Behavior**: When in View mode, the note title is displayed cleanly above the panel. When toggled to **Edit** mode, the title appears right in the panel inside the YAML editor.
- **Syntax Highlighting**: Clicking `[Edit]` opens an in-panel CodeMirror YAML editor with syntax highlighting, line numbers, and dark theme support.
- **Automatic Timestamps**: `created` and `updated` dates are automatically tracked and non-editable.
- **One-line Summary**: Hiding the panel via `[Hide]` collapses it into a concise one-line summary displaying Author, Created date, and Updated date.
- **Properties Inspector**: In View mode, tags and aliases are rendered as interactive badges alongside custom metadata.

---

## Raw YAML Source

When editing the note on disk or viewing in source mode, the frontmatter is standard YAML:

```yaml
---
title: Frontmatter & Note Properties
tags:
  - metadata
  - frontmatter
author: Newtbook Team
date: 2026-10-17
status: active
---
```

---

## Benefits in Newtbook
1. **Obsidian Compatibility**: Newtbook respects `.obsidian` conventions and standard frontmatter without mutating your files.
2. **Metadata Preservation**: Saving notes in the editor preserves your frontmatter formatting and structure intact.
3. **Search & Organization**: Tags and metadata enable future indexing, search, and dynamic aggregation.

Next: Check out [[Reference/Markdown Cheat Sheet|Markdown Cheat Sheet]] and [[Plugins/Custom Codeblocks|Custom Codeblocks]].
