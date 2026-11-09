---
title: Markdown Cheat Sheet
tags:
  - reference
  - markdown
---

# Markdown Cheat Sheet

A concise reference guide for markdown syntax supported in Newtbook.

---

## Headers
```markdown
# Heading 1
## Heading 2
### Heading 3
#### Heading 4
##### Heading 5
###### Heading 6
```

---

## Emphasis
```markdown
**Bold Text** or __Bold Text__
*Italic Text* or _Italic Text_
***Bold & Italic***
~~Strikethrough~~
`Inline Code`
```

---

## Lists & Tasks
```markdown
- Unordered item
  - Indented item
1. Numbered item 1
2. Numbered item 2
- [ ] Incomplete task checkbox
- [x] Completed task checkbox
```

---

## Links & Images
```markdown
[[Note Name]]
[[Note Name|Custom Display Label]]
[External Link](https://example.com)
![Image Caption](assets/image.png)
```

---

## Blockquotes & Dividers
```markdown
> Single-line blockquote
> Multi-line blockquote

---
```

---

## Diagrams & Charts
```markdown
```mermaid
graph LR
    A --> B
```

```dot
digraph G {
    A -> B;
}
```

```chart
type: bar
data:
  labels: [Q1, Q2]
  datasets: [{ label: Metric, data: [10, 20] }]
```

```excalidraw
{ "elements": [...] }
```
```
See [[07 - Diagrams & Visualizations|Diagrams & Visualizations Guide]] for rich working examples.

---

Return to [[00 - Start Here|Start Here]].
