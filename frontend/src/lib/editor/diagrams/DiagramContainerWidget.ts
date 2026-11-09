import { WidgetType, EditorView } from '@codemirror/view';
import { getDiagramEngine } from './registry';
import { openLightbox } from '../../stores/lightbox';
import { openExcalidrawModal } from '../../stores/excalidrawModal';

export class DiagramContainerWidget extends WidgetType {
  constructor(
    readonly lang: string,
    readonly code: string,
    readonly fromPos: number,
    readonly toPos: number
  ) {
    super();
  }

  eq(other: DiagramContainerWidget): boolean {
    return (
      other.lang === this.lang &&
      other.code === this.code &&
      other.fromPos === this.fromPos &&
      other.toPos === this.toPos
    );
  }

  toDOM(view: EditorView): HTMLElement {
    const container = document.createElement('div');
    container.className =
      'cm-diagram-container my-4 rounded-md border border-[#2e2e32] bg-[#1a1a1e] overflow-hidden select-none transition-all shadow-sm';

    // 1. Header Bar
    const header = document.createElement('div');
    header.className =
      'cm-diagram-header flex items-center justify-between px-3 py-1.5 bg-[#222226] border-b border-[#2e2e32] text-xs';

    // Left: Engine Badge
    const badge = document.createElement('span');
    badge.className = 'font-mono text-[11px] font-semibold text-[#a1a1aa] uppercase tracking-wider';
    badge.textContent = this.lang;
    header.appendChild(badge);

    // Right: Action buttons
    const actions = document.createElement('div');
    actions.className = 'flex items-center space-x-1.5';

    // State for copy / zoom
    let lastRenderResult: any = null;

    // Zoom / Lightbox button
    const zoomBtn = document.createElement('button');
    zoomBtn.type = 'button';
    zoomBtn.className =
      'px-2 py-0.5 text-[11px] text-[#a1a1aa] hover:text-[#f4f4f5] hover:bg-[#2e2e34] rounded transition-colors cursor-pointer';
    zoomBtn.textContent = 'Zoom';
    zoomBtn.title = 'Open in full-screen zoom lightbox';
    zoomBtn.onclick = (e) => {
      e.preventDefault();
      e.stopPropagation();
      if (lastRenderResult) {
        let content = '';
        if (lastRenderResult.copyType === 'image/png' && typeof lastRenderResult.copyContent === 'string') {
          content = lastRenderResult.copyContent;
          openLightbox(lastRenderResult.title || this.lang, 'image', content);
        } else if (lastRenderResult.element) {
          const svgEl = lastRenderResult.element.querySelector('svg');
          if (svgEl) {
            content = svgEl.outerHTML;
            openLightbox(lastRenderResult.title || this.lang, 'svg', content);
          }
        }
      }
    };
    actions.appendChild(zoomBtn);

    // Copy Button
    const copyBtn = document.createElement('button');
    copyBtn.type = 'button';
    copyBtn.className =
      'px-2 py-0.5 text-[11px] text-[#a1a1aa] hover:text-[#f4f4f5] hover:bg-[#2e2e34] rounded transition-colors cursor-pointer';
    copyBtn.textContent = 'Copy';
    copyBtn.title = 'Copy diagram image';
    copyBtn.onclick = async (e) => {
      e.preventDefault();
      e.stopPropagation();
      if (!lastRenderResult) return;

      try {
        if (lastRenderResult.copyType === 'svg' && typeof lastRenderResult.copyContent === 'string') {
          if (navigator?.clipboard?.writeText) {
            await navigator.clipboard.writeText(lastRenderResult.copyContent);
          }
          copyBtn.textContent = 'Copied!';
          setTimeout(() => (copyBtn.textContent = 'Copy'), 2000);
        } else if (lastRenderResult.copyType === 'image/png') {
          if (navigator?.clipboard?.writeText) {
            await navigator.clipboard.writeText(lastRenderResult.copyContent);
          }
          copyBtn.textContent = 'Copied!';
          setTimeout(() => (copyBtn.textContent = 'Copy'), 2000);
        }
      } catch (err) {
        console.error('Failed to copy diagram', err);
        copyBtn.textContent = 'Error';
        setTimeout(() => (copyBtn.textContent = 'Copy'), 2000);
      }
    };
    actions.appendChild(copyBtn);

    // If Excalidraw, add "Edit Drawing" whiteboard button
    if (this.lang.toLowerCase() === 'excalidraw') {
      const drawBtn = document.createElement('button');
      drawBtn.type = 'button';
      drawBtn.className =
        'px-2 py-0.5 text-[11px] text-emerald-400 font-medium hover:text-emerald-300 hover:bg-[#2e2e34] rounded transition-colors cursor-pointer';
      drawBtn.textContent = 'Edit Drawing';
      drawBtn.title = 'Open interactive whiteboard modal';
      drawBtn.onclick = (e) => {
        e.preventDefault();
        e.stopPropagation();
        openExcalidrawModal(this.code, (newCode) => {
          // Replace code inside block
          const firstLine = view.state.doc.lineAt(this.fromPos);
          const endLine = view.state.doc.lineAt(this.toPos);
          const replaceFrom = firstLine.to + 1;
          const replaceTo = endLine.from - 1;
          view.dispatch({
            changes: {
              from: replaceFrom,
              to: Math.max(replaceFrom, replaceTo),
              insert: newCode,
            },
          });
        });
      };
      actions.appendChild(drawBtn);
    }

    // Edit Source button
    const editBtn = document.createElement('button');
    editBtn.type = 'button';
    editBtn.className =
      'px-2 py-0.5 text-[11px] text-[#a1a1aa] hover:text-[#f4f4f5] hover:bg-[#2e2e34] rounded transition-colors cursor-pointer';
    editBtn.textContent = 'Edit Source';
    editBtn.title = 'Switch to code editor';
    editBtn.onclick = (e) => {
      e.preventDefault();
      e.stopPropagation();
      view.dispatch({
        selection: { anchor: this.fromPos + 3 },
      });
      view.focus();
    };
    actions.appendChild(editBtn);

    header.appendChild(actions);
    container.appendChild(header);

    // 2. Diagram Body
    const body = document.createElement('div');
    body.className = 'cm-diagram-body p-4 min-h-[100px] flex items-center justify-center';
    body.innerHTML =
      '<div class="text-xs text-stone-500 animate-pulse flex items-center space-x-2"><span>Rendering diagram...</span></div>';
    container.appendChild(body);

    // 3. Render Async
    (async () => {
      try {
        const engine = await getDiagramEngine(this.lang);
        if (!engine) {
          throw new Error(`Diagram engine not found for: ${this.lang}`);
        }

        const isDark = document.documentElement.classList.contains('dark') || true;
        const res = await engine.render(this.code, body, { isDark });
        lastRenderResult = res;

        body.innerHTML = '';
        body.appendChild(res.element);
      } catch (err: any) {
        console.error('Diagram rendering error:', err);
        body.innerHTML = '';

        const errorBox = document.createElement('div');
        errorBox.className =
          'w-full p-3 rounded bg-red-950/40 border border-red-800/50 text-red-300 text-xs font-mono select-text';
        errorBox.innerHTML = `
          <div class="font-bold mb-1 flex items-center space-x-1">
            <span>⚠️ Diagram Syntax Error</span>
          </div>
          <div class="whitespace-pre-wrap overflow-x-auto text-[11px] leading-relaxed text-red-200/90">${
            err?.message || String(err)
          }</div>
          <div class="mt-2 text-[11px] text-red-400">Click "Edit Source" above to fix the syntax.</div>
        `;
        body.appendChild(errorBox);
      }
    })();

    return container;
  }
}
