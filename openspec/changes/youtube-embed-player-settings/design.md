# Design

## Context

See `proposal.md` for background and motivation regarding YouTube IFrame Player parameters and settings integration.

## Goals / Non-Goals

**Goals:**
- Replace dummy text placeholders with responsive, interactive YouTube `<iframe>` players in live preview.
- Support privacy-enhanced embedding (`youtube-nocookie.com`) as default.
- Suppress external video recommendations using `rel=0`.
- Expose all useful player options in `manifest.json` for global and notebook-level customization.
- Support start timestamp offsets in URLs and video IDs.

**Non-Goals:**
- Injecting third-party tracking scripts into the Newtbook parent application.
- Overriding browser policies regarding unmuted autoplay.

## Decisions

### 1. Settings Schema in `manifest.json`
- Declare the following settings in `config/plugins/youtube-embed/manifest.json`:
  - `privacy_enhanced`: boolean, default `true`, scope `global_with_override`
  - `rel_same_channel`: boolean, default `true`, scope `global_with_override`
  - `playsinline`: boolean, default `true`, scope `global_only`
  - `show_controls`: boolean, default `true`, scope `global_with_override`
  - `autoplay`: boolean, default `false`, scope `global_only`
  - `default_width`: number, default `640`, scope `global_with_override`

### 2. Parameter Extraction & IFrame Construction
- In `config/plugins/youtube-embed/client.js`:
  - Parse video ID (11 chars) and optional timestamp (`t` or `start` in seconds or `XmYs`).
  - Read evaluated settings via `window.newtbook.getSetting(key, 'youtube-embed')`.
  - Build query string:
    - Domain: `privacy_enhanced ? 'www.youtube-nocookie.com' : 'www.youtube.com'`
    - `rel=0` if `rel_same_channel`
    - `playsinline=1` if `playsinline`
    - `controls=1` or `controls=0` based on `show_controls`
    - `autoplay=1&mute=1` if `autoplay`
    - `start=${startSeconds}` if offset present
  - Inject `<iframe>` into a 16:9 responsive wrapper with `aspect-video w-full`.

## Risks / Trade-offs

- [Risk: Offline network unavailability] → If offline, the iframe will display standard browser network unavailable state without crashing the editor workspace.
