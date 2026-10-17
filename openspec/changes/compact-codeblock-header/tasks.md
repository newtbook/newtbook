# Tasks

## 1. Widget and Style Updates

- [x] 1.1 Update `CodeBlockHeaderWidget` in `frontend/src/lib/editor/livePreview.ts` to render a text-only copy button ("Copy" / "Copied!") with no icons and compact typography
- [x] 1.2 Update `frontend/src/app.css` to reduce vertical margins and padding on `.cm-codeblock-header-line`, `.cm-codeblock-close-line`, `.cm-codeblock-first-line`, and `.cm-codeblock-last-line`

## 2. Verification

- [x] 2.1 Rebuild frontend with `npm run build` and ensure clean compilation
- [x] 2.2 Rebuild and run Docker container with `docker compose up -d --build`
- [x] 2.3 Verify in Playwright: code header bar is compact with reduced padding, and copy button displays pure text without icons
