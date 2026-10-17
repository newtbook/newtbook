# Design

## Context

The code block header bar is implemented via `CodeBlockHeaderWidget` in `frontend/src/lib/editor/livePreview.ts` and styled in `frontend/src/app.css`. Currently, the header line and codeblock container boundaries use `0.75rem` margins and `6px` padding, creating excessive vertical gaps in reading mode. In addition, the copy button contains emoji icons (`📋` / `✅`).

## Goals / Non-Goals

**Goals:**
- Compact vertical spacing: Reduce top and bottom margins on the header line and container cap from `0.75rem` to `0.35rem`, and reduce vertical padding from `6px` to `2px`.
- Text-only button: Render the copy button purely as text ("Copy" / "Copied!") with no emoji icons.
- Ensure text sizing and typography feel balanced and unobtrusive (`text-[11px]`).

**Non-Goals:**
- Changing syntax coloring or language resolution.
- Altering the Live Preview fence toggling behavior.

## Decisions

### 1. Minimalist Text-Only Copy Button
- **Choice**: Simplify `copyBtn.innerHTML` in `CodeBlockHeaderWidget` to plain text content (`"Copy"` initially, and `"Copied!"` upon successful clipboard copy).
- **Rationale**: Removes visual clutter, avoids OS-specific emoji rendering differences, and saves horizontal and vertical space.

### 2. Tightened CSS Spacing
- **Choice**:
  - `.cm-codeblock-header-line`: `margin-top: 0.35rem; padding-top: 3px; padding-bottom: 3px;`
  - `.cm-codeblock-close-line`: `margin-bottom: 0.35rem;`
  - `.cm-codeblock-first-line`: `margin-top: 0.35rem;`
  - `.cm-codeblock-last-line`: `margin-bottom: 0.35rem;`
  - `.cm-codeblock-header`: line-height `1.3`, button size `text-[11px] px-1.5 py-0.5`.
- **Rationale**: Keeps the code block distinct from surrounding prose while avoiding unnecessary dead vertical space.

## Risks / Trade-offs

- **[Risk]** Compact button being too small for easy clicking.
  → **Mitigation**: Retain `px-2 py-0.5` touch padding and subtle hover background (`hover:bg-[#292524]`) to keep the target easy to click.
