# Design

## Context

See `proposal.md` for background and root cause analysis regarding CodeMirror 6's `cm-widgetBuffer` inline elements.

## Goals / Non-Goals

**Goals:**
- Eliminate the ~1em empty space above and below the code block header text and copy button.
- Make the code block header line snug (~24px total height including borders and padding).

**Non-Goals:**
- Modifying CodeMirror's internal extension logic or TypeScript widget classes.
- Altering the typography or functionality of the language label or copy button.

## Decisions

### 1. Flex container and buffer suppression on `.cm-codeblock-header-line`
- **Choice**: Apply `display: flex !important; align-items: center !important;` to `.cm-codeblock-header-line`, and `display: none !important;` to `.cm-codeblock-header-line .cm-widgetBuffer` in `frontend/src/app.css`.
- **Alternatives Considered**:
  - *Setting line-height to 0 on `.cm-codeblock-header-line`*: Does not prevent inline block flow wrapping around the div.
  - *Setting `position: absolute` on `.cm-widgetBuffer`*: Leaves potential overflow artifacts and complicates flex centering.
- **Rationale**: Flex layout cleanly lays out the header widget across 100% width while suppressing the zero-width inline buffer images that otherwise form separate line boxes.

## Risks / Trade-offs

- [Risk: Cursor focus on widget buffer in view mode] → In live preview mode, clicking the code block or header line immediately enters edit mode where the opening fence line is shown as editable raw text (` ```lang `) without `.cm-codeblock-header-line`, preserving normal text navigation.
