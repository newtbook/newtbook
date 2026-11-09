---
title: Diagrams & Visualizations
tags:
  - diagrams
  - mermaid
  - graphviz
  - chart
  - excalidraw
created: '2026-11-07 15:00'
updated: '2026-11-07 15:00'
---

# Diagrams & Visualizations

Newtbook provides native, pure client-side visual diagram rendering directly inside your markdown notes. All diagram engines are bundled locally and execute in the browser with **zero external network requests**, completely preserving your privacy and offline access.

Each diagram features an interactive header bar:
- **Type Badge**: Displays the diagram language identifier.
- **Zoom**: Opens a full-screen, high-resolution pan-and-zoom lightbox overlay.
- **Copy**: Copies the diagram SVG or PNG directly to your system clipboard.
- **Edit Source / Edit Drawing**: Quickly switch into raw markdown code or open visual whiteboard editors.

---

## 1. Mermaid Flowcharts & Sequence Diagrams

Mermaid allows you to describe diagrams using simple text syntax. Fenced code blocks with ````mermaid` automatically render into crisp SVG graphics.

### Architecture Flowchart

```mermaid
graph TD
    Client["Client Browser (Svelte 5 + CodeMirror 6)"] -->|"REST & SSE"| Backend["Rust Backend (Axum + Tokio)"]
    Backend -->|"Embedded Assets"| FrontendDist["Compiled Assets (rust-embed)"]
    Backend -->|"Local Git Operations"| GitRepo["Notebook Git Repository (git2)"]
    Backend -->|"Filesystem Watcher"| Notify["Vault Sync (notify)"]
```

### Note Autosave Sequence

```mermaid
sequenceDiagram
    autonumber
    actor User
    participant Editor as CodeMirror 6
    participant Store as Svelte State
    participant Backend as Axum Server
    participant Git as Local Git Repo

    User->>Editor: Types keystroke
    Editor->>Store: Debounced change event (300ms)
    Store->>Backend: PUT /api/notebooks/{id}/notes/{path}
    Backend->>Git: Write file to vault
    Backend-->>Store: 200 OK (updated_at timestamp)
    Store-->>User: Display "Saved" status badge
```

---

## 2. Graphviz (DOT) Graphs

Write standard Graphviz DOT syntax using ````dot` or ````graphviz`. Diagrams are compiled to SVG right inside your browser using Graphviz WebAssembly (`@hpcc-js/wasm-graphviz`).

```dot
digraph AST {
    node [shape=box, style=rounded];
    
    Document -> Frontmatter;
    Document -> Heading1;
    Document -> Paragraph;
    Document -> CodeBlock;
    
    Paragraph -> Text;
    Paragraph -> Wikilink;
    
    Wikilink -> Target;
    Wikilink -> Alias;
}
```

---

## 3. Chart.js (Data Metrics & Charts)

Render statistical data charts using ````chart`. You can write configuration in clean **YAML** (or standard JSON), parsed automatically via `js-yaml`.

### Monthly Writing Progress

```chart
type: bar
data:
  labels:
    - January
    - February
    - March
    - April
    - May
    - June
  datasets:
    - label: Notes Created
      data: [14, 22, 19, 27, 35, 42]
      backgroundColor: "rgba(16, 185, 129, 0.65)"
      borderColor: "rgba(16, 185, 129, 1)"
      borderWidth: 1
    - label: Words Written (x100)
      data: [45, 68, 60, 85, 110, 135]
      backgroundColor: "rgba(59, 130, 246, 0.65)"
      borderColor: "rgba(59, 130, 246, 1)"
      borderWidth: 1
options:
  height: 280
```

---

## 4. Excalidraw (Sketchy Whiteboard Drawings)

Newtbook supports hand-drawn sketchy diagrams using Excalidraw scenes in ````excalidraw` code blocks. Click the **"Edit Drawing"** button in the header bar above any Excalidraw block to open the interactive whiteboard editor, draw shapes, and save changes directly back to your note!

```excalidraw
{
  "type": "excalidraw",
  "version": 2,
  "source": "newtbook",
  "elements": [
    {
      "id": "box1",
      "type": "rectangle",
      "x": 40,
      "y": 40,
      "width": 140,
      "height": 70,
      "strokeColor": "#10b981",
      "backgroundColor": "transparent",
      "fillStyle": "hachure",
      "strokeWidth": 2,
      "roughness": 1,
      "opacity": 100,
      "roundness": { "type": 3 }
    },
    {
      "id": "text1",
      "type": "text",
      "x": 65,
      "y": 65,
      "width": 90,
      "height": 20,
      "fontSize": 16,
      "fontFamily": 1,
      "text": "Markdown",
      "strokeColor": "#e2e8f0"
    },
    {
      "id": "arrow1",
      "type": "arrow",
      "x": 190,
      "y": 75,
      "width": 100,
      "height": 0,
      "strokeColor": "#94a3b8",
      "strokeWidth": 2,
      "roughness": 1,
      "points": [[0, 0], [100, 0]]
    },
    {
      "id": "box2",
      "type": "rectangle",
      "x": 300,
      "y": 40,
      "width": 140,
      "height": 70,
      "strokeColor": "#3b82f6",
      "backgroundColor": "transparent",
      "fillStyle": "hachure",
      "strokeWidth": 2,
      "roughness": 1,
      "opacity": 100,
      "roundness": { "type": 3 }
    },
    {
      "id": "text2",
      "type": "text",
      "x": 340,
      "y": 65,
      "width": 60,
      "height": 20,
      "fontSize": 16,
      "fontFamily": 1,
      "text": "Diagram",
      "strokeColor": "#e2e8f0"
    }
  ],
  "appState": {
    "viewBackgroundColor": "transparent"
  }
}
```
