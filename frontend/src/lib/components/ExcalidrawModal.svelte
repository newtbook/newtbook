<script lang="ts">
  import { excalidrawModalStore, closeExcalidrawModal } from '../stores/excalidrawModal';
  import { onMount, tick } from 'svelte';

  type Tool = 'select' | 'rectangle' | 'ellipse' | 'arrow' | 'line' | 'text';
  type ViewMode = 'visual' | 'json';

  let viewMode = $state<ViewMode>('visual');
  let activeTool = $state<Tool>('rectangle');
  let strokeColor = $state('#60a5fa');
  let hasFill = $state(true);
  let elements = $state<any[]>([]);
  let selectedIndex = $state<number | null>(null);

  let currentJson = $state('');
  let parseError = $state('');

  let svgElement: SVGSVGElement | null = $state(null);
  let rough: any = null;

  // Drawing state
  let isDrawing = $state(false);
  let startX = $state(0);
  let startY = $state(0);
  let currentX = $state(0);
  let currentY = $state(0);

  const colors = [
    { label: 'White', value: '#e2e8f0' },
    { label: 'Slate', value: '#94a3b8' },
    { label: 'Sky', value: '#60a5fa' },
    { label: 'Emerald', value: '#4ade80' },
    { label: 'Amber', value: '#facc15' },
    { label: 'Coral', value: '#f87171' },
    { label: 'Violet', value: '#c084fc' },
  ];

  $effect(() => {
    if ($excalidrawModalStore.isOpen) {
      currentJson = $excalidrawModalStore.code || '';
      parseError = '';
      loadElementsFromJson(currentJson);
      loadRough();
    }
  });

  async function loadRough() {
    if (!rough) {
      const mod = await import('roughjs');
      rough = mod.default || mod;
    }
    await tick();
    renderAll();
  }

  function loadElementsFromJson(raw: string) {
    if (!raw.trim()) {
      elements = [];
      return;
    }
    try {
      const data = JSON.parse(raw.trim());
      elements = Array.isArray(data) ? data : (data.elements || []);
    } catch (e: any) {
      elements = [];
      parseError = `Could not parse scene JSON: ${e.message}`;
    }
  }

  function syncJsonFromElements() {
    const payload = {
      type: 'excalidraw',
      version: 2,
      source: 'newtbook',
      elements: elements,
      appState: {
        viewBackgroundColor: 'transparent',
        gridSize: 20,
      },
    };
    currentJson = JSON.stringify(payload, null, 2);
  }

  function handleSave() {
    if (!$excalidrawModalStore.onSave) {
      closeExcalidrawModal();
      return;
    }

    if (viewMode === 'visual') {
      syncJsonFromElements();
      $excalidrawModalStore.onSave(currentJson.trim());
      closeExcalidrawModal();
    } else {
      try {
        if (currentJson.trim()) {
          JSON.parse(currentJson.trim());
        }
        $excalidrawModalStore.onSave(currentJson.trim());
        closeExcalidrawModal();
      } catch (e: any) {
        parseError = `Invalid JSON: ${e.message}`;
      }
    }
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      closeExcalidrawModal();
    } else if (e.key === 'Delete' || e.key === 'Backspace') {
      if (viewMode === 'visual' && selectedIndex !== null) {
        deleteSelected();
      }
    }
  }

  function deleteSelected() {
    if (selectedIndex !== null && selectedIndex >= 0 && selectedIndex < elements.length) {
      elements = elements.filter((_, idx) => idx !== selectedIndex);
      selectedIndex = null;
      renderAll();
    }
  }

  function clearAll() {
    if (confirm('Clear entire whiteboard?')) {
      elements = [];
      selectedIndex = null;
      renderAll();
    }
  }

  // Render RoughJS elements onto the SVG
  function renderAll() {
    if (!svgElement || !rough) return;

    // Clear everything except <defs>
    const defs = svgElement.querySelector('defs');
    svgElement.innerHTML = '';
    if (defs) {
      svgElement.appendChild(defs);
    }

    const rc = rough.svg(svgElement);

    elements.forEach((el, index) => {
      const isSelected = selectedIndex === index;
      const stroke = isSelected ? '#38bdf8' : (el.strokeColor || '#e2e8f0');
      const fill = el.backgroundColor === 'transparent' ? undefined : el.backgroundColor;
      const strokeWidth = isSelected ? (el.strokeWidth || 2) + 1 : (el.strokeWidth || 2);
      const roughness = el.roughness ?? 1;

      const opts: any = {
        stroke,
        strokeWidth,
        roughness,
      };
      if (fill && fill !== 'transparent') {
        opts.fill = fill;
        opts.fillStyle = el.fillStyle || 'hachure';
      }

      let node: SVGElement | null = null;
      if (el.type === 'rectangle') {
        node = rc.rectangle(el.x, el.y, el.width, el.height, opts);
      } else if (el.type === 'ellipse') {
        node = rc.ellipse(el.x + el.width / 2, el.y + el.height / 2, el.width, el.height, opts);
      } else if (el.type === 'line') {
        const p1 = el.points?.[0] || [0, 0];
        const p2 = el.points?.[1] || [el.width, el.height];
        node = rc.line(el.x + p1[0], el.y + p1[1], el.x + p2[0], el.y + p2[1], opts);
      } else if (el.type === 'arrow') {
        const p1 = el.points?.[0] || [0, 0];
        const p2 = el.points?.[1] || [el.width, 0];
        const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
        g.appendChild(rc.line(el.x + p1[0], el.y + p1[1], el.x + p2[0], el.y + p2[1], opts));

        const angle = Math.atan2(p2[1] - p1[1], p2[0] - p1[0]);
        const headLen = 14;
        const h1x = el.x + p2[0] - headLen * Math.cos(angle - Math.PI / 6);
        const h1y = el.y + p2[1] - headLen * Math.sin(angle - Math.PI / 6);
        const h2x = el.x + p2[0] - headLen * Math.cos(angle + Math.PI / 6);
        const h2y = el.y + p2[1] - headLen * Math.sin(angle + Math.PI / 6);
        g.appendChild(rc.line(el.x + p2[0], el.y + p2[1], h1x, h1y, opts));
        g.appendChild(rc.line(el.x + p2[0], el.y + p2[1], h2x, h2y, opts));
        node = g;
      } else if (el.type === 'text') {
        const textNode = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        textNode.setAttribute('x', `${el.x}`);
        textNode.setAttribute('y', `${el.y + (el.fontSize || 18)}`);
        textNode.setAttribute('fill', stroke);
        textNode.setAttribute('font-family', 'sans-serif');
        textNode.setAttribute('font-size', `${el.fontSize || 18}px`);
        textNode.textContent = el.text || '';
        node = textNode;
      }

      if (node) {
        node.setAttribute('data-element-index', String(index));
        node.style.cursor = 'pointer';
        svgElement.appendChild(node);
      }
    });

    // Render in-progress drawing preview
    if (isDrawing) {
      renderPreview(rc);
    }
  }

  function renderPreview(rc: any) {
    if (!svgElement) return;
    const w = currentX - startX;
    const h = currentY - startY;
    const fill = hasFill ? `${strokeColor}22` : undefined;
    const opts: any = {
      stroke: strokeColor,
      strokeWidth: 2,
      roughness: 1.2,
    };
    if (fill) {
      opts.fill = fill;
      opts.fillStyle = 'hachure';
    }

    let previewNode: SVGElement | null = null;
    if (activeTool === 'rectangle') {
      const rx = Math.min(startX, currentX);
      const ry = Math.min(startY, currentY);
      previewNode = rc.rectangle(rx, ry, Math.abs(w), Math.abs(h), opts);
    } else if (activeTool === 'ellipse') {
      const rx = Math.min(startX, currentX);
      const ry = Math.min(startY, currentY);
      const ew = Math.abs(w);
      const eh = Math.abs(h);
      previewNode = rc.ellipse(rx + ew / 2, ry + eh / 2, ew, eh, opts);
    } else if (activeTool === 'line') {
      previewNode = rc.line(startX, startY, currentX, currentY, opts);
    } else if (activeTool === 'arrow') {
      const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
      g.appendChild(rc.line(startX, startY, currentX, currentY, opts));
      const angle = Math.atan2(h, w);
      const headLen = 14;
      g.appendChild(rc.line(currentX, currentY, currentX - headLen * Math.cos(angle - Math.PI / 6), currentY - headLen * Math.sin(angle - Math.PI / 6), opts));
      g.appendChild(rc.line(currentX, currentY, currentX - headLen * Math.cos(angle + Math.PI / 6), currentY - headLen * Math.sin(angle + Math.PI / 6), opts));
      previewNode = g;
    }

    if (previewNode) {
      previewNode.setAttribute('id', 'drawing-preview');
      svgElement.appendChild(previewNode);
    }
  }

  function getSvgCoords(e: MouseEvent): { x: number; y: number } {
    if (!svgElement) return { x: e.clientX, y: e.clientY };
    const rect = svgElement.getBoundingClientRect();
    return {
      x: Math.round(e.clientX - rect.left),
      y: Math.round(e.clientY - rect.top),
    };
  }

  function handleMouseDown(e: MouseEvent) {
    if (viewMode !== 'visual') return;
    const { x, y } = getSvgCoords(e);

    if (activeTool === 'select') {
      // Find element clicked
      const target = (e.target as HTMLElement)?.closest('[data-element-index]');
      if (target) {
        const idx = Number(target.getAttribute('data-element-index'));
        selectedIndex = idx;
      } else {
        selectedIndex = null;
      }
      renderAll();
      return;
    }

    if (activeTool === 'text') {
      const text = prompt('Enter text for label:');
      if (text && text.trim()) {
        elements.push({
          id: `text-${Date.now()}`,
          type: 'text',
          x,
          y,
          width: text.length * 10,
          height: 24,
          text: text.trim(),
          fontSize: 18,
          strokeColor,
          roughness: 0,
        });
        renderAll();
      }
      return;
    }

    isDrawing = true;
    startX = x;
    startY = y;
    currentX = x;
    currentY = y;
    selectedIndex = null;
  }

  function handleMouseMove(e: MouseEvent) {
    if (!isDrawing || viewMode !== 'visual') return;
    const { x, y } = getSvgCoords(e);
    currentX = x;
    currentY = y;
    renderAll();
  }

  function handleMouseUp(e: MouseEvent) {
    if (!isDrawing || viewMode !== 'visual') return;
    isDrawing = false;
    const { x, y } = getSvgCoords(e);
    currentX = x;
    currentY = y;

    const w = currentX - startX;
    const h = currentY - startY;

    if (Math.abs(w) < 5 && Math.abs(h) < 5) {
      renderAll();
      return;
    }

    const fill = hasFill ? `${strokeColor}22` : 'transparent';

    let newEl: any = null;
    if (activeTool === 'rectangle') {
      newEl = {
        id: `rect-${Date.now()}`,
        type: 'rectangle',
        x: Math.min(startX, currentX),
        y: Math.min(startY, currentY),
        width: Math.abs(w),
        height: Math.abs(h),
        strokeColor,
        backgroundColor: fill,
        fillStyle: 'hachure',
        strokeWidth: 2,
        roughness: 1.2,
      };
    } else if (activeTool === 'ellipse') {
      newEl = {
        id: `ellipse-${Date.now()}`,
        type: 'ellipse',
        x: Math.min(startX, currentX),
        y: Math.min(startY, currentY),
        width: Math.abs(w),
        height: Math.abs(h),
        strokeColor,
        backgroundColor: fill,
        fillStyle: 'hachure',
        strokeWidth: 2,
        roughness: 1.2,
      };
    } else if (activeTool === 'line') {
      newEl = {
        id: `line-${Date.now()}`,
        type: 'line',
        x: startX,
        y: startY,
        width: w,
        height: h,
        points: [[0, 0], [w, h]],
        strokeColor,
        strokeWidth: 2,
        roughness: 1.2,
      };
    } else if (activeTool === 'arrow') {
      newEl = {
        id: `arrow-${Date.now()}`,
        type: 'arrow',
        x: startX,
        y: startY,
        width: w,
        height: h,
        points: [[0, 0], [w, h]],
        strokeColor,
        strokeWidth: 2,
        roughness: 1.2,
      };
    }

    if (newEl) {
      elements.push(newEl);
      selectedIndex = elements.length - 1;
    }

    renderAll();
  }

  function switchMode(mode: ViewMode) {
    if (mode === 'json' && viewMode === 'visual') {
      syncJsonFromElements();
    } else if (mode === 'visual' && viewMode === 'json') {
      loadElementsFromJson(currentJson);
      renderAll();
    }
    viewMode = mode;
  }
</script>

<svelte:window onkeydown={handleKeyDown} />

{#if $excalidrawModalStore.isOpen}
  <div
    class="fixed inset-0 z-50 bg-black/85 backdrop-blur-sm flex flex-col items-center justify-center p-4 sm:p-6"
    role="dialog"
    aria-modal="true"
  >
    <div class="w-full max-w-5xl h-[85vh] bg-[#141416] border border-[#27272a] rounded-xl shadow-2xl flex flex-col overflow-hidden">
      <!-- Top Bar: Header & Controls -->
      <header class="flex flex-wrap items-center justify-between px-5 py-3 border-b border-[#27272a] bg-[#0f0f11] gap-3">
        <div class="flex items-center space-x-3">
          <div class="w-3 h-3 rounded-full bg-purple-500 animate-pulse"></div>
          <div>
            <h2 class="text-sm font-bold text-stone-100 flex items-center space-x-2">
              <span>Excalidraw Whiteboard</span>
              <span class="px-2 py-0.5 rounded text-[10px] bg-purple-950/80 border border-purple-500/30 text-purple-300 font-mono">
                Visual Canvas
              </span>
            </h2>
            <p class="text-[11px] text-stone-400">Draw architecture boxes, sketchy arrows & notes directly into your markdown note.</p>
          </div>
        </div>

        <!-- Mode Switcher -->
        <div class="flex items-center bg-[#1e1e22] rounded-lg p-0.5 border border-[#2e2e34]">
          <button
            type="button"
            class="px-3 py-1 text-xs rounded-md font-medium transition cursor-pointer {viewMode === 'visual' ? 'bg-[#2a2a30] text-white shadow-sm' : 'text-stone-400 hover:text-stone-200'}"
            onclick={() => switchMode('visual')}
          >
            🎨 Visual Canvas
          </button>
          <button
            type="button"
            class="px-3 py-1 text-xs rounded-md font-medium transition cursor-pointer {viewMode === 'json' ? 'bg-[#2a2a30] text-white shadow-sm' : 'text-stone-400 hover:text-stone-200'}"
            onclick={() => switchMode('json')}
          >
            {'{ }'} JSON Source
          </button>
        </div>

        <!-- Actions -->
        <div class="flex items-center space-x-2">
          <button
            type="button"
            class="px-3 py-1.5 text-xs bg-[#242428] hover:bg-[#323238] text-stone-300 rounded-lg transition cursor-pointer"
            onclick={closeExcalidrawModal}
          >
            Cancel
          </button>
          <button
            type="button"
            class="px-4 py-1.5 text-xs bg-emerald-600 hover:bg-emerald-500 text-white font-medium rounded-lg transition shadow-md cursor-pointer flex items-center space-x-1.5"
            onclick={handleSave}
          >
            <span>✓</span>
            <span>Save to Note</span>
          </button>
        </div>
      </header>

      <!-- Subheader Toolbar (Visual Mode) -->
      {#if viewMode === 'visual'}
        <div class="flex flex-wrap items-center justify-between px-5 py-2.5 bg-[#18181c] border-b border-[#27272a] gap-3 text-xs">
          <!-- Shape Tools -->
          <div class="flex items-center space-x-1">
            <button
              type="button"
              class="px-2.5 py-1.5 rounded-lg font-medium transition flex items-center space-x-1 cursor-pointer {activeTool === 'select' ? 'bg-sky-600 text-white shadow' : 'bg-[#222226] text-stone-300 hover:bg-[#2b2b30]'}"
              onclick={() => (activeTool = 'select')}
              title="Select / Move Elements"
            >
              <span>↖</span>
              <span>Select</span>
            </button>
            <button
              type="button"
              class="px-2.5 py-1.5 rounded-lg font-medium transition flex items-center space-x-1 cursor-pointer {activeTool === 'rectangle' ? 'bg-purple-600 text-white shadow' : 'bg-[#222226] text-stone-300 hover:bg-[#2b2b30]'}"
              onclick={() => (activeTool = 'rectangle')}
              title="Rectangle Box"
            >
              <span>▭</span>
              <span>Rectangle</span>
            </button>
            <button
              type="button"
              class="px-2.5 py-1.5 rounded-lg font-medium transition flex items-center space-x-1 cursor-pointer {activeTool === 'ellipse' ? 'bg-purple-600 text-white shadow' : 'bg-[#222226] text-stone-300 hover:bg-[#2b2b30]'}"
              onclick={() => (activeTool = 'ellipse')}
              title="Ellipse / Circle"
            >
              <span>◯</span>
              <span>Ellipse</span>
            </button>
            <button
              type="button"
              class="px-2.5 py-1.5 rounded-lg font-medium transition flex items-center space-x-1 cursor-pointer {activeTool === 'arrow' ? 'bg-purple-600 text-white shadow' : 'bg-[#222226] text-stone-300 hover:bg-[#2b2b30]'}"
              onclick={() => (activeTool = 'arrow')}
              title="Sketchy Arrow"
            >
              <span>↗</span>
              <span>Arrow</span>
            </button>
            <button
              type="button"
              class="px-2.5 py-1.5 rounded-lg font-medium transition flex items-center space-x-1 cursor-pointer {activeTool === 'line' ? 'bg-purple-600 text-white shadow' : 'bg-[#222226] text-stone-300 hover:bg-[#2b2b30]'}"
              onclick={() => (activeTool = 'line')}
              title="Straight Line"
            >
              <span>—</span>
              <span>Line</span>
            </button>
            <button
              type="button"
              class="px-2.5 py-1.5 rounded-lg font-medium transition flex items-center space-x-1 cursor-pointer {activeTool === 'text' ? 'bg-purple-600 text-white shadow' : 'bg-[#222226] text-stone-300 hover:bg-[#2b2b30]'}"
              onclick={() => (activeTool = 'text')}
              title="Text Label"
            >
              <span>T</span>
              <span>Text</span>
            </button>
          </div>

          <!-- Color Palette & Fill Options -->
          <div class="flex items-center space-x-3">
            <div class="flex items-center space-x-1.5">
              <span class="text-stone-400 text-[11px]">Color:</span>
              {#each colors as c}
                <button
                  type="button"
                  class="w-5 h-5 rounded-full border transition cursor-pointer {strokeColor === c.value ? 'ring-2 ring-white scale-110 border-white' : 'border-stone-600 hover:scale-105'}"
                  style="background-color: {c.value};"
                  title={c.label}
                  onclick={() => (strokeColor = c.value)}
                ></button>
              {/each}
            </div>

            <button
              type="button"
              class="px-2 py-1 rounded border text-[11px] transition cursor-pointer {hasFill ? 'bg-purple-950/60 border-purple-500/40 text-purple-300' : 'bg-[#222226] border-stone-700 text-stone-400'}"
              onclick={() => (hasFill = !hasFill)}
            >
              {hasFill ? 'Fill: On' : 'Fill: Off'}
            </button>

            <!-- Delete / Clear -->
            <div class="flex items-center space-x-1 pl-2 border-l border-[#2e2e34]">
              {#if selectedIndex !== null}
                <button
                  type="button"
                  class="px-2.5 py-1 bg-red-950/70 border border-red-500/40 text-red-300 hover:bg-red-900/80 rounded transition cursor-pointer"
                  onclick={deleteSelected}
                  title="Delete Selected Shape"
                >
                  Delete Selected
                </button>
              {/if}
              <button
                type="button"
                class="px-2.5 py-1 bg-[#222226] hover:bg-[#2e2e34] text-stone-400 hover:text-stone-200 rounded transition cursor-pointer"
                onclick={clearAll}
                title="Clear entire canvas"
              >
                Clear
              </button>
            </div>
          </div>
        </div>
      {/if}

      <!-- Main Canvas Area -->
      <div class="flex-1 relative bg-[#0d0d0f] overflow-hidden flex flex-col">
        {#if viewMode === 'visual'}
          <div
            class="flex-1 w-full h-full relative cursor-crosshair overflow-hidden select-none"
            onmousedown={handleMouseDown}
            onmousemove={handleMouseMove}
            onmouseup={handleMouseUp}
            role="application"
            aria-label="Interactive drawing canvas"
          >
            <svg
              bind:this={svgElement}
              class="w-full h-full absolute inset-0"
              style="background-image: radial-gradient(#25252a 1px, transparent 1px); background-size: 24px 24px;"
            >
              <defs>
                <pattern id="grid-dots" width="24" height="24" patternUnits="userSpaceOnUse">
                  <circle cx="2" cy="2" r="1" fill="#2c2c34" />
                </pattern>
              </defs>
            </svg>

            <!-- Bottom Status Indicator -->
            <div class="absolute bottom-3 left-4 text-[11px] text-stone-500 flex items-center space-x-3 pointer-events-none">
              <span>Shapes: {elements.length}</span>
              <span>•</span>
              <span>Tool: {activeTool}</span>
              <span>•</span>
              <span>Roughness: 1.2</span>
              <span>•</span>
              <span>Click &amp; drag to sketch</span>
            </div>
          </div>
        {:else}
          <!-- JSON Source View -->
          <div class="flex-1 p-4 flex flex-col space-y-2 overflow-hidden bg-[#09090b]">
            {#if parseError}
              <div class="px-3 py-2 bg-red-950/50 border border-red-800 text-red-300 text-xs rounded font-mono">
                {parseError}
              </div>
            {/if}
            <textarea
              class="flex-1 w-full p-4 font-mono text-xs bg-[#0c0c0e] border border-[#27272a] rounded-lg text-purple-300 resize-none focus:outline-none focus:border-purple-500 leading-relaxed"
              bind:value={currentJson}
              placeholder="Paste Excalidraw JSON with elements array..."
              spellcheck="false"
            ></textarea>
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}