# Tasks

## 1. Dependencies and Modular Diagram Setup

- [x] 1.1 Install client-side diagram dependencies (`mermaid`, `@hpcc-js/wasm-graphviz`, `chart.js`, `@excalidraw/utils`, `@excalidraw/excalidraw`) and verify Vite build resolves all imports cleanly.
- [x] 1.2 Create `frontend/src/lib/editor/diagrams/` directory and implement lazy loader registry for dynamic import of diagram renderers.

## 2. Diagram Engines Implementation

- [x] 2.1 Implement `mermaidRenderer.ts` with lazy `import('mermaid')`, SVG generation, dark/light theme switching, and syntax error interception; verify rendering via test snippet.
- [x] 2.2 Implement `graphvizRenderer.ts` with lazy `@hpcc-js/wasm-graphviz`, WASM asset handling, dark theme stroke adaptation, and verify DOT graph rendering.
- [x] 2.3 Implement `chartRenderer.ts` with `chart.js` and `js-yaml` parsing supporting both YAML and JSON definitions, canvas creation, and theme colors; verify bar and line chart rendering.
- [x] 2.4 Implement `excalidrawRenderer.ts` using `@excalidraw/utils` (`exportToSvg`) for static SVG drawing previews from scene JSON.

## 3. CodeMirror 6 Diagram Container Widget & Editor Integration

- [x] 3.1 Implement `DiagramContainerWidget` in `livePreview.ts` with header bar showing diagram type badge, "Copy" button, "Zoom" button, and "Edit" button.
- [x] 3.2 Implement non-blocking inline error banner displaying diagnostic messages when diagram code has syntax errors.
- [x] 3.3 Wire fenced code block parsing in `livePreview.ts` so `mermaid`, `dot`, `graphviz`, `chart`, and `excalidraw` render via `DiagramContainerWidget` when cursor is outside the block.
- [x] 3.4 Verify that placing the cursor inside the block reveals the raw markdown fence for editing.

## 4. Lightbox & Excalidraw Whiteboard Modal

- [x] 4.1 Implement `DiagramLightboxModal.svelte` with full-scale pan/zoom and close action; wire it to the diagram container zoom button.
- [x] 4.2 Implement `ExcalidrawModal.svelte` mounting the interactive Excalidraw whiteboard, loading the block's current JSON scene, and saving the updated scene back into the note.
- [x] 4.3 Verify that clicking "Edit Drawing" opens the modal and saving updates the note document in CodeMirror.

## 5. Showcase Notebook Demonstration & Integration Verification

- [x] 5.1 Create `notebooks/Showcase/07 - Diagrams & Visualizations.md` with working examples for Mermaid (flowchart & sequence), Graphviz DOT, Chart.js (YAML), and Excalidraw.
- [x] 5.2 Update `notebooks/Showcase/00 - Start Here.md` and `Markdown Cheat Sheet.md` to reference the new diagrams guide.
- [x] 5.3 Verify showcase test suite (`cargo test --test showcase_tests`) passes with the updated showcase vault structure.
- [x] 5.4 Run full frontend build (`npm run build`) and backend tests (`cargo test`) to ensure zero errors and clean offline bundling.
