# Design

## Context

Newtbook's editor utilizes CodeMirror 6 with a custom live preview plugin (`livePreview.ts`). The system already parses markdown code blocks via Lezer syntax trees and possesses a plugin registry with a `codeblockRenderers` map. However, rich diagramming tools (Mermaid, Graphviz, Chart.js, Excalidraw) are currently unbundled, and the live preview currently formats code blocks either with raw styling or basic custom widgets.

All rendering must be purely client-side and offline-capable without runtime network dependencies, conforming to the offline-first mandate in `AGENTS.md`.

## Goals / Non-Goals

**Goals:**
- Provide client-side rendering for Mermaid (`mermaid`), Graphviz (`dot`/`graphviz`), Chart.js (`chart` via YAML or JSON), and Excalidraw (`excalidraw`).
- Maintain code-splitting: heavy diagram libraries must be lazy-loaded on demand when a matching code block is encountered.
- Deliver an interactive diagram container in live preview with a unified header (type badge, copy SVG/PNG, lightbox expand modal, edit toggle).
- Support interactive visual drawing for Excalidraw through a full-screen whiteboard modal that persists updated scene JSON into the markdown note.
- Provide non-blocking syntax error diagnostics directly within the diagram container when syntax is invalid.
- Add showcase documentation in `notebooks/Showcase/07 - Diagrams & Visualizations.md`.

**Non-Goals:**
- Server-side rendering (e.g. PlantUML, Kroki daemon, headless Chrome).
- External network CDN dependencies or online image generator APIs.
- Replacing the primary CodeMirror markdown editor with a standalone diagram canvas.

## Decisions

### 1. Diagram Architecture & Engine Selection
- **Mermaid**: Use `mermaid` npm package. Render SVGs using `mermaid.render(id, text)`. Dynamic import via `await import('mermaid')`.
- **Graphviz (DOT)**: Use `@hpcc-js/wasm-graphviz` (or `@hpcc-js/wasm`). The WebAssembly binary is bundled by Vite as a local asset served by Axum. Dynamic import via `await import(...)`.
- **Chart.js**: Use `chart.js` with auto registration. Parse configuration blocks using `js-yaml` (which parses both YAML and JSON). Render into an HTML5 `<canvas>`.
- **Excalidraw**: Use `@excalidraw/utils` for lightweight static SVG preview (`exportToSvg`) in the live preview editor, and dynamically load `@excalidraw/excalidraw` in a Svelte modal component only when the user clicks "Edit Drawing".
  - *Alternative considered*: Loading the full `@excalidraw/excalidraw` React/Svelte canvas inside every inline codeblock widget. *Rejected*: Causes severe performance degradation and huge bundle overhead when notes contain multiple drawings.

### 2. Live Preview Widget & Container Shell
- Implement a unified `DiagramWidget` extending `WidgetType` in `livePreview.ts` (or modularized into `src/lib/editor/diagrams/`).
- The widget DOM structure:
  ```text
  +--------------------------------------------------------------+
  | .cm-diagram-container                                        |
  |   +--------------------------------------------------------+ |
  |   | .cm-diagram-header                                     | |
  |   |   [Engine Badge]       [Zoom] [Copy Image] [Edit/Draw] | |
  |   +--------------------------------------------------------+ |
  |   | .cm-diagram-body                                       | |
  |   |   (Rendered SVG or Canvas)                             | |
  |   +--------------------------------------------------------+ |
  |   | (Optional) .cm-diagram-error                           | |
  |   |   "SyntaxError: ..."                                   | |
  |   +--------------------------------------------------------+ |
  +--------------------------------------------------------------+
  ```
- Clicking "Edit" or clicking/arrowing into the code block sets selection inside the block, triggering CodeMirror's live preview reveal to show the raw editable code.

### 3. Excalidraw Modal Integration
- Create `ExcalidrawModal.svelte` that mounts the interactive Excalidraw component.
- When launched, it passes the existing scene elements and appState extracted from the code block.
- On save, it serializes the scene elements to JSON and dispatches a transaction in CodeMirror replacing the fenced block text.

### 4. Lightbox Modal
- Create a shared `DiagramLightboxModal.svelte` (or integrate into an app-level modal) that displays the diagram SVG/canvas with pan and zoom controls (drag to pan, mousewheel to zoom, reset button).

### 5. Theme Integration
- Expose a theme change listener / store helper:
  - Mermaid: Set `mermaid.initialize({ theme: isDark ? 'dark' : 'default' })`.
  - Chart.js: Set default gridline color to `rgba(255,255,255,0.1)` and text color to `#94a3b8` in dark mode.
  - Graphviz: Configure default graph attributes (`bgcolor=transparent`, `fontcolor=#e2e8f0`, `color=#64748b`) in dark mode.
  - Excalidraw: Pass `theme: isDark ? 'dark' : 'light'`.

## Risks / Trade-offs

- **[Risk] Bundle size growth with heavy dependencies** → *Mitigation*: Ensure all diagram packages (`mermaid`, `@hpcc-js/wasm-graphviz`, `chart.js`, `@excalidraw/*`) are dynamic imports split into separate Vite chunks. They are only fetched by the browser when a diagram code block is parsed.
- **[Risk] WASM file loading in offline / Docker environment** → *Mitigation*: Configure Vite's asset handling for `.wasm` files so they are placed in `dist/assets` and served locally by Rust Axum without requiring external URLs.
- **[Risk] React dependency for Excalidraw in a Svelte project** → *Mitigation*: `@excalidraw/excalidraw` requires React. If embedding the full canvas in Svelte, use a lightweight React root mount (`react-dom/client`) specifically inside `ExcalidrawModal.svelte`, or use a standalone wrapper, keeping React confined strictly to the modal bundle.

## Migration Plan

- Non-breaking addition: Existing markdown notes and standard code blocks are completely unaffected.
- Any notes that previously had ````mermaid` blocks rendered as plain syntax-highlighted code will now render as visual diagrams.
