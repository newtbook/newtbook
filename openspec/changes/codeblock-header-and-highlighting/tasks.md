# Tasks

## 1. Dependencies and Multi-Language Highlighting

- [x] 1.1 Add `@codemirror/language-data` to `frontend/package.json` and verify installation succeeds with `npm install`
- [x] 1.2 Import `languages` from `@codemirror/language-data` and configure `codeLanguages: languages` in `frontend/src/lib/components/Editor.svelte`

## 2. Code Block Header Bar Widget and Fence Toggling

- [x] 2.1 Implement `CodeBlockHeaderWidget` in `frontend/src/lib/editor/livePreview.ts` rendering the language label (or italicized `plain text`) and an interactive "Copy" button with "Copied!" feedback
- [x] 2.2 Update `FencedCode` visitor in `frontend/src/lib/editor/livePreview.ts` to replace the opening fence line with `CodeBlockHeaderWidget` and collapse the closing fence line when cursor is outside the code block
- [x] 2.3 Ensure raw backticks and language tag are revealed with formatting token styling when the cursor enters the code block or fence lines
- [x] 2.4 Add styling in `frontend/src/app.css` for code block header bars, borders, rounded corners, and copy button hover/active states

## 3. Build and End-to-End Verification

- [x] 3.1 Build the frontend with `npm run build` and ensure zero TypeScript or Svelte compiler errors
- [x] 3.2 Rebuild and run the Docker container with `docker compose up -d --build`
- [x] 3.3 Verify in Playwright: tagged blocks (Rust, TS, Bash, Python) and untagged blocks render without backticks, show language headers and copy buttons, syntax coloring applies, and backticks appear when editing
