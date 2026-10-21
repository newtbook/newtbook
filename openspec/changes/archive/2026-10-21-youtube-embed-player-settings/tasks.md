# Tasks

## 1. Plugin Manifest and Settings Schema

- [x] 1.1 Update `config/plugins/youtube-embed/manifest.json` to register schema definitions for `privacy_enhanced`, `rel_same_channel`, `playsinline`, and `show_controls`

## 2. YouTube Embed Player Implementation

- [x] 2.1 Update `config/plugins/youtube-embed/client.js` to parse video IDs, timestamps (`start`), and read settings to construct responsive `<iframe>` players pointing to `youtube-nocookie.com` with `rel=0` and `playsinline=1`
- [x] 2.2 Update fallback renderer in `frontend/src/lib/plugins/registry.ts` to match `youtube-nocookie.com`, `rel=0`, and `playsinline=1` parameters

## 3. Build and End-to-End Verification

- [x] 3.1 Rebuild frontend with `npm run build` and ensure clean compilation
- [x] 3.2 Rebuild and restart Docker container with `docker compose up -d --build`
- [x] 3.3 Verify in Playwright: opening `Plugins/YouTube Integration` renders the real YouTube `<iframe>` player with `youtube-nocookie.com`, `rel=0`, and custom player width, without placeholder text
