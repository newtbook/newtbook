---
title: Local Media & Attachments
tags:
  - media
  - attachments
  - offline
---

# Local Media & Attachments

Newtbook is built with an **offline-first architecture**. All media assets and attachments are stored locally within your notebook directory, ensuring that your notebooks remain completely self-contained and private without external CDN dependencies.

---

## 1. Vector Graphics (SVG)

Newtbook's logo is rendered as a clean, local vector graphic:

![Newtbook Vector Logo](/logo.svg)

*The vector logo scales crisply at any DPI or magnification.*

---

## 2. Raster Graphics (PNG)

High-resolution raster images (such as screenshots, diagrams, and photos) can be embedded with standard markdown syntax:

![Newtbook Mascot PNG](/logo.png)

---

## 3. Storage & Portability

- Local files placed in your vault's `assets/` directory stay synced with your notes.
- When committing changes via Git, attachments are tracked together with your markdown notes.
- No external HTTP requests are made when viewing or editing your notebooks.

Continue to [[06 - Frontmatter & Metadata|YAML Frontmatter & Metadata →]].
