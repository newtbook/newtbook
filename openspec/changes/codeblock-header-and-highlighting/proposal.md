# Proposal

## Why

Fenced code blocks in Newtbook currently display raw markdown backtick markers (` ``` `) even in live preview mode and lack multi-language syntax highlighting across popular languages. Hiding backtick delimiters during viewing and adding a language header bar with a copy button delivers an Obsidian-grade reading and editing experience.

## What Changes

- **Live Preview Code Block Header Bar**: In viewing mode (when the cursor is outside the code block), triple backtick fence lines are hidden, and a full-width header bar is rendered atop the code block displaying the language identifier (left) and a "Copy" button (right).
- **Untagged Code Block Support**: Code blocks without a language tag display the header bar with an italicized `"plain text"` label and the copy button.
- **Interactive Editing Reveal**: When the cursor enters the code block or rests on the fence lines, raw backticks and the language tag are revealed for direct in-place editing.
- **Multi-Language Syntax Highlighting**: Integrate `@codemirror/language-data` into CodeMirror 6's markdown extension to provide rich syntax highlighting across `shell`/`bash`, `js`, `ts`, `rust`, `md`, `json`, `yaml`, `toml`, `python`, and other popular programming languages.

## Capabilities

### New Capabilities
<!-- None -->

### Modified Capabilities
- `editor-workspace`: Enhances live preview markdown rendering to include code block language header bars, clipboard copy action, interactive fence visibility toggling, and multi-language syntax highlighting.

## Impact

- **Frontend Dependencies**: Adds `@codemirror/language-data` to `frontend/package.json`.
- **Editor & Live Preview**: Updates `frontend/src/lib/components/Editor.svelte` to configure `codeLanguages` on the markdown extension, and enhances `frontend/src/lib/editor/livePreview.ts` with code block header widgets and fence decoration toggling.
- **Styles**: Updates `frontend/src/app.css` for code block container borders, rounded corners, and header bar typography.
