# Tasks

## 1. Custom Codeblock Editor and Plugin Updates

- [x] 1.1 Update `frontend/src/lib/editor/livePreview.ts` to replace custom codeblocks line-by-line (firstLine replaced with CustomCodeblockWidget, subsequent lines collapsed) to prevent RangeError from multi-line replacements
- [x] 1.2 Update `frontend/src/app.css` to add styling for `.cm-custom-codeblock-line` and `.cm-custom-codeblock-hidden` (`display: none !important;`)
- [x] 1.3 Update `frontend/src/lib/plugins/registry.ts` YouTube codeblock renderer to support raw 11-character video IDs (`dQw4w9WgXcQ`) in addition to full URLs

## 2. Build and Verification

- [x] 2.1 Rebuild frontend with `npm run build` and ensure clean compilation
- [x] 2.2 Rebuild and restart Docker container with `docker compose up -d --build`
- [x] 2.3 Verify in Playwright: opening `Plugins/YouTube Integration` and `Plugins/Custom Codeblocks` renders the YouTube player without RangeError, correctly updates page content, and clicking into the codeblock exposes edit mode
