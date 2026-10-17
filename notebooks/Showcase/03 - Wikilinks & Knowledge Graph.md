---
title: Wikilinks & Knowledge Connections
tags:
  - wikilinks
  - zettelkasten
  - linking
---

# Wikilinks & Knowledge Graph

At the core of the Obsidian philosophy is **non-linear, interconnected thinking**. Newtbook fully supports Obsidian-compatible `[[Wikilinks]]` that allow you to link notes together seamlessly.

---

## Direct Wikilinks

Typing `[[01 - Typography & Styling]]` creates a direct clickable link to that note:
- [[01 - Typography & Styling]]
- [[02 - Interactive Tasks]]
- [[00 - Start Here]]

When your cursor is elsewhere, the link renders cleanly as a clickable badge. Clicking it immediately opens the target note and updates your sidebar tree.

---

## Aliased Wikilinks (`[[Target|Display Label]]`)

You can provide custom display text using the pipe `|` character:
- Learn about fonts and headings: [[01 - Typography & Styling|Visual Typography Guide]]
- Check your daily tasks: [[02 - Interactive Tasks|Action Items]]
- Open the quick cheat sheet: [[Reference/Markdown Cheat Sheet|Syntax Cheat Sheet]]

---

## Cross-Folder & Path Linking

Wikilinks work across folders within your vault:
- Subfolder link: [[Reference/Keyboard Shortcuts|Keyboard Shortcuts]]
- Plugin demo link: [[Plugins/Custom Codeblocks|Custom Codeblock Widgets]]

---

## Non-Existent Note Prompts

If you create a wikilink to a note that doesn't exist yet—such as `[[Future Ideas]]`—clicking the link will prompt you:
> *Note "Future Ideas.md" does not exist. Create it now?*

Confirming creates the new note in your vault automatically!

Proceed to [[04 - Code & Highlighting|Code Blocks & Syntax Highlighting →]].
