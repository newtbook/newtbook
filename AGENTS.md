# Agent Guidelines & Project Instructions

Welcome to Newtbook. When contributing or operating as an AI coding agent on this codebase, adhere to the following workflow instructions and project standards.

## 1. Feature Requests & Changes (OpenSpec Workflow)

- **Mandatory OpenSpec Usage**: All feature requests, behavioral changes, enhancements, and non-trivial modifications MUST use OpenSpec (`openspec`).
- **Proposal & Planning Phase**:
  - Propose and design the feature first using OpenSpec (e.g. `/openspec-propose`, `/openspec-explore`, or `openspec propose <change-name>`).
  - Ensure the change includes `proposal.md`, `design.md`, delta specifications under `specs/`, and an actionable `tasks.md`.
  - Validate the proposal with `openspec validate <change-name> --strict` before starting implementation.
- **Implementation Phase**:
  - Execute the tasks defined in `tasks.md` step-by-step (e.g. `/openspec-apply-change`).
  - Keep `tasks.md` updated as tasks progress and complete.
  - Verify every change thoroughly: ensure frontend builds cleanly (`npm run build`), backend compiles and tests pass (`cargo check` / `cargo test`), and container or browser functionality is verified where applicable.
- **Specification Sync & Archival**:
  - Keep specifications synchronized and archive completed changes once implementation and verification are finished (`openspec archive <change-name>` or `/openspec-archive-change`).

## 2. Commit After Each Feature

- **Mandatory Feature Commits**: Immediately after a feature has been implemented, verified, and all tasks completed, commit the changes to git.
- **Feature-Scoped Commits**:
  - Commit all changes belonging to that feature together (code, tests, styling, notebook updates, and OpenSpec artifacts).
  - Use clear Conventional Commit messages formatted by feature scope (e.g. `feat(editor): ...`, `feat(frontmatter): ...`, `spec(codeblock): ...`).
  - Do not leave completed feature changes uncommitted before moving on to subsequent requests.

## 3. Technology Stack & Key Conventions

- **Backend**: Rust (Axum, Tokio, `git2`, `notify`, `rust-embed`). Standalone executable serving embedded frontend assets.
- **Frontend**: Svelte 5, TypeScript, Vite, Tailwind CSS, and CodeMirror 6 live preview editor.
- **Offline-First**: Absolutely no external CDN dependencies or remote scripts at runtime.
- **Deployment**: Single container built and orchestrated with `docker compose up -d --build`.
