# Tasks

## 1. Vault Scaffolding and Assets

- [x] 1.1 Create showcase directory structure under `notebooks/Showcase/` including `assets/`, `Reference/`, and `Plugins/` subdirectories, and verify with filesystem check
- [x] 1.2 Copy local media assets (`assets/newtbook-logo.svg` and `assets/newtbook-logo.png`) into `notebooks/Showcase/assets/` and verify files exist
- [x] 1.3 Create `.newtbook/config.yaml` with vault name "Newtbook Showcase" and default note "00 - Start Here.md", and verify YAML validity

## 2. Core Feature Showcase Notes

- [x] 2.1 Author `00 - Start Here.md` with welcoming introduction, feature guide, and wikilink navigation table of contents
- [x] 2.2 Author `01 - Typography & Styling.md` demonstrating H1-H6 headings, bold, italic, bold-italic, strikethrough, inline code badges, blockquotes, and horizontal dividers
- [x] 2.3 Author `02 - Interactive Tasks.md` with task lists (`- [ ]` and `- [x]`) and verify click-to-toggle interactivity
- [x] 2.4 Author `03 - Wikilinks & Knowledge Graph.md` with direct wikilinks, custom display aliases, and cross-folder links
- [x] 2.5 Author `04 - Code & Highlighting.md` with syntax-highlighted codeblocks in Rust, TypeScript, Python, and Bash
- [x] 2.6 Author `05 - Media & Attachments.md` embedding the local SVG and PNG logo assets using standard markdown image syntax
- [x] 2.7 Author `06 - Frontmatter & Metadata.md` with rich YAML frontmatter attributes (tags, aliases, author, date, status)
- [x] 2.8 Author reference guides `Reference/Markdown Cheat Sheet.md` and `Reference/Keyboard Shortcuts.md`
- [x] 2.9 Author plugin showcase `Plugins/Custom Codeblocks.md` demonstrating plugin codeblock widgets

## 3. Provisioning, Plugins, and Automated Discovery

- [x] 3.1 Update default vault auto-provisioning in `src/config.rs` to register the Showcase vault when initializing notebooks
- [x] 3.2 Implement plugin showcase page synchronization in `src/plugin.rs` so installed plugins contribute notes from `showcase/` into `notebooks/Showcase/Plugins/`
- [x] 3.3 Create a sample installed plugin in `config/plugins/youtube-embed` with a contributed showcase note demonstrating video embedding
- [x] 3.4 Add backend unit and integration tests in `tests/` verifying that the Showcase vault is registered and plugin-contributed showcase pages are resolved

## 4. Verification and Live Testing

- [x] 4.1 Run `cargo test` to verify all backend unit and integration tests pass
- [ ] 4.2 Verify via browser or Playwright on `http://localhost:8080/` that the Showcase vault loads, displays notes and images, renders plugin-contributed pages, and navigates wikilinks with zero console errors
