# Spec Delta

## ADDED Requirements

### Requirement: Diagram and visualization showcase demonstration
The showcase notebook SHALL contain a dedicated diagrams and visualizations guide demonstrating live, rendered examples of Mermaid, Graphviz DOT, Chart.js, and Excalidraw code blocks.

#### Scenario: Dedicated diagrams showcase note present
- **WHEN** the showcase notebook is provisioned and opened in Newtbook
- **THEN** a note titled `07 - Diagrams & Visualizations.md` is present in the vault root and indexed in `00 - Start Here.md`.

#### Scenario: Multi-engine working examples demonstrated
- **WHEN** the user views `07 - Diagrams & Visualizations.md` in live preview mode
- **THEN** the note renders interactive examples including a Mermaid architecture flowchart and sequence diagram, a Graphviz DOT network graph, a Chart.js metric chart in YAML format, and an Excalidraw hand-drawn diagram.
