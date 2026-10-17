---
title: Custom Codeblocks & Plugins
tags:
  - plugins
  - extensions
  - codeblocks
---

# Plugin Extensions & Custom Codeblocks

Newtbook features an extensible **plugin architecture** with both client-side UI hooks and server-side background workers.

---

## 1. Custom Codeblock Renderers

Plugins can register custom markdown codeblock handlers via the frontend plugin API:

```javascript
window.newtbook.registerCodeblockRenderer('youtube', (container, code) => {
  const videoId = code.trim();
  container.innerHTML = `<div class="aspect-video w-full max-w-xl rounded overflow-hidden bg-black/60 flex items-center justify-center border border-[#383431] text-xs text-emerald-400">Embedded Video: ${videoId}</div>`;
});
```

---

## 2. Live Plugin Example

When the `youtube` renderer is registered, the following codeblock:

````markdown
```youtube
dQw4w9WgXcQ
```
````

Renders as an interactive visual widget instead of plain text!

```youtube
dQw4w9WgXcQ
```

---

## 3. Server-Side Workers & Dynamic Pages

Plugins can also run scheduled server-side tasks configured in `manifest.json`. When background workers run, they can generate new pages directly into your vault, update data asynchronously, and optionally auto-commit changes to Git!

Return to [[00 - Start Here|Start Here]].
