# Proposal

## Why

Newtbook provides a rich, self-hosted Obsidian-compatible notebook experience—including live preview markdown rendering, interactive tasks, wikilinks, YAML frontmatter, Git synchronization, local media handling, and full-stack plugins. However, users starting a fresh installation or exploring the application have only an empty vault or a brief placeholder note, making it difficult to discover and evaluate the full range of supported features. Providing a comprehensive, pre-built Example Showcase Notebook serves as an interactive tour, living documentation, and automated test fixture for all current and future capabilities.

## What Changes

- Create a structured, self-contained example notebook vault (`notebooks/Showcase` or embedded asset) populated with realistic, interrelated notes demonstrating:
  - **Live Preview Typography**: H1-H6 headings with cursor-sensitive `#` folding, bold, italic, bold-italic, strikethrough, and blockquotes with accent borders.
  - **Interactive Checklists & Tasks**: GFM task items (`- [ ]` and `- [x]`) that toggle on click in both source and visual mode.
  - **Wikilinks & Navigation**: Inter-note wikilinks (`[[Note]]`), aliased wikilinks (`[[Target|Display Label]]`), and broken-link creation prompts.
  - **Local Media & Embeds**: Local images (including the Newtbook mascot logo), vector graphics, and standard markdown image syntax (`![Caption](path)`).
  - **Code Blocks & Syntax Highlighting**: Fenced code blocks across multiple languages (Rust, JavaScript, Python, Shell) with theme-aligned syntax coloring.
  - **Frontmatter Metadata**: Rich YAML frontmatter blocks showing tags, aliases, author, and dates rendered in the interactive Frontmatter Panel.
  - **Plugin Extensions**: Demonstration notes utilizing custom plugin codeblock renderers (such as video embeds and custom widgets).
  - **Plugin-Contributed Showcase Pages**: When plugins are installed, they can contribute demonstration or documentation pages into the showcase notebook (under `Plugins/<plugin-id>/` or dynamically via background workers), ensuring new capabilities are directly discoverable in the showcase vault.
  - **Vault Configuration**: A valid `.newtbook/config.yaml` inside the showcase vault demonstrating per-vault title overrides, default opening note, and Git sync settings.
- Ensure the showcase notebook is provisioned by default or easily loaded in Docker and local development setups.

## Capabilities

### New Capabilities
- `example-notebook`: Specifications for the structure, contents, media assets, configuration, and default provisioning of the comprehensive Newtbook Showcase Vault.

### Modified Capabilities
<!-- None: existing capability contracts remain unchanged -->

## Impact

- **Filesystem / Assets**: Adds a new example vault directory under `notebooks/Showcase/` with structured notes, subdirectories, and local assets.
- **Backend / Configuration**: Extends default vault initialization in `src/config.rs` to provision or register the showcase notebook when initializing a new instance.
- **Frontend / UX**: Provides immediate, rich content for testing editor behavior, link transitions, and theme rendering upon startup.
