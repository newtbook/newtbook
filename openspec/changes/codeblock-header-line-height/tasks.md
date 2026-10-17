# Tasks

## 1. CSS Rules Update

- [x] 1.1 Update `frontend/src/app.css` to add `display: flex !important; align-items: center !important;` to `.cm-codeblock-header-line`
- [x] 1.2 Update `frontend/src/app.css` to add `display: none !important;` to `.cm-codeblock-header-line .cm-widgetBuffer`

## 2. Build and Verification

- [x] 2.1 Rebuild frontend with `npm run build` and ensure clean compilation
- [x] 2.2 Rebuild and restart Docker container with `docker compose up -d --build`
- [x] 2.3 Verify in Playwright: inspect `.cm-codeblock-header-line` computed height and layout in `04 - Code & Highlighting`, confirming it renders snug (~24px) without extra ~1em vertical gap on top or bottom
