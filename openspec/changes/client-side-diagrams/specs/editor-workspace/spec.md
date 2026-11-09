# Spec Delta

## ADDED Requirements

### Requirement: Client-side diagram rendering in live preview
The system SHALL detect fenced code blocks with language identifiers `mermaid`, `dot`, `graphviz`, `chart`, and `excalidraw` in live preview mode and render them as interactive client-side visual diagrams without making external network requests.

#### Scenario: Mermaid diagram rendered
- **WHEN** a note containing a ````mermaid` fenced code block is viewed with cursor outside the block
- **THEN** the system renders the parsed Mermaid diagram as an inline SVG graphic.

#### Scenario: Graphviz DOT diagram rendered
- **WHEN** a note containing a ````dot` or ````graphviz` fenced code block is viewed with cursor outside the block
- **THEN** the system renders the Graphviz DOT graph as an inline SVG graphic using client-side WebAssembly.

#### Scenario: Chart.js diagram rendered from YAML or JSON
- **WHEN** a note containing a ````chart` fenced code block specifying configuration in YAML or JSON format is viewed with cursor outside the block
- **THEN** the system parses the configuration and renders an interactive HTML5 canvas chart.

#### Scenario: Excalidraw diagram rendered
- **WHEN** a note containing an ````excalidraw` fenced code block with scene data is viewed with cursor outside the block
- **THEN** the system renders the hand-drawn sketch as an inline SVG graphic.

### Requirement: Interactive diagram container header actions
The system SHALL display an action header bar above rendered diagrams providing diagram type identification, source editing toggle, lightbox zoom expansion, and image copy actions.

#### Scenario: Toggle into raw source edit mode
- **WHEN** the user clicks the "Edit" button in the diagram header or places the editor cursor inside the fenced block
- **THEN** the rendered diagram is replaced by the raw code block editor showing syntax highlighting.

#### Scenario: Open diagram in lightbox zoom view
- **WHEN** the user clicks the zoom/expand button on a rendered diagram
- **THEN** the system opens an interactive modal overlay displaying the diagram at full scale with pan and zoom capabilities.

#### Scenario: Copy diagram graphic to clipboard
- **WHEN** the user clicks the copy button in the diagram header
- **THEN** the system copies the rendered diagram image data (SVG or PNG) to the system clipboard and displays a confirmation tooltip.

### Requirement: Interactive Excalidraw whiteboard editor modal
The system SHALL provide an interactive whiteboard modal editor for ````excalidraw` code blocks that allows users to draw visual sketches and persist the updated scene JSON back into the note.

#### Scenario: Launch Excalidraw modal from diagram
- **WHEN** the user clicks "Edit Drawing" on an Excalidraw diagram block
- **THEN** the system opens a full-screen whiteboard modal loaded with the block's current drawing elements.

#### Scenario: Save drawing back to note
- **WHEN** the user modifies shapes or drawings in the Excalidraw modal and clicks "Save"
- **THEN** the system updates the fenced ````excalidraw` code block contents in the note document with the new scene JSON and closes the modal.

### Requirement: Non-blocking diagram syntax error display
The system SHALL handle invalid diagram syntax gracefully by displaying an inline diagnostic banner indicating the error message and line number without crashing or corrupting the editor view.

#### Scenario: Syntax error in diagram definition
- **WHEN** a diagram code block contains invalid syntax that fails engine parsing
- **THEN** the system displays an inline warning banner with the parser error message and a button to edit the raw source.

### Requirement: Dynamic code-splitting for diagram libraries
The system SHALL load diagram rendering dependencies dynamically on demand upon encountering their respective code block tags rather than bundling all diagram engines into the primary editor entry bundle.

#### Scenario: Note without diagrams opened
- **WHEN** a user opens a note containing only standard markdown and plain code blocks
- **THEN** the system does not load the Mermaid, Graphviz, Chart.js, or Excalidraw library chunks into browser memory.

### Requirement: Diagram theme synchronization
The system SHALL synchronize diagram styling and color palettes with the active Newtbook theme (light or dark mode).

#### Scenario: Active dark theme applied
- **WHEN** the application is in dark mode
- **THEN** rendered Mermaid, Graphviz, Chart.js, and Excalidraw diagrams adapt their background transparency, text colors, and stroke lines to remain legible against dark backgrounds.
