# Proposal

## Why

The `youtube-embed` plugin currently renders a mock text placeholder instead of an interactive YouTube player. Additionally, users need configurable options for privacy-enhanced mode (`youtube-nocookie.com`), distraction-free related video recommendations (`rel=0`), inline mobile playback (`playsinline=1`), player controls, and start timestamps in both global and notebook settings.

## What Changes

- Replace the mock text box in `config/plugins/youtube-embed/client.js` with an interactive `<iframe>` player embedded in an `aspect-video` card.
- Add schema definitions in `config/plugins/youtube-embed/manifest.json` for:
  - `privacy_enhanced` (boolean, default: `true`, scope: `global_with_override`): Uses `www.youtube-nocookie.com` to prevent tracking cookies before user interaction.
  - `rel_same_channel` (boolean, default: `true`, scope: `global_with_override`): Passes `rel=0` to only recommend videos from the same channel when playback ends.
  - `playsinline` (boolean, default: `true`, scope: `global_only`): Passes `playsinline=1` for inline mobile playback.
  - `show_controls` (boolean, default: `true`, scope: `global_with_override`): Controls display of playback buttons and seek bar.
- Add support for video start timestamp offsets (`t`, `start`) parsed from codeblock input.
- Keep fallback renderer in `frontend/src/lib/plugins/registry.ts` aligned with the same privacy and parameter defaults.

## Capabilities

### New Capabilities
- `plugin-system`: Configurable YouTube video embedder with privacy-enhanced mode and distraction-free playback parameters.

### Modified Capabilities

## Impact

- Plugin files: `config/plugins/youtube-embed/manifest.json` and `client.js`.
- Frontend plugin registry: `frontend/src/lib/plugins/registry.ts`.
- Settings UI: Plugin settings automatically appear in the Settings Modal under Plugin Settings with support for global values and notebook overrides.
