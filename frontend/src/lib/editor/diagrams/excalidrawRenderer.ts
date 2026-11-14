import type { DiagramEngineDefinition } from './registry';

export const excalidrawEngine: DiagramEngineDefinition = {
  id: 'excalidraw',
  name: 'Excalidraw',
  tags: ['excalidraw'],
  supportsWhiteboard: true,
  render: async (code: string, container: HTMLElement, options) => {
    const roughModule = await import('roughjs');
    const rough = roughModule.default || roughModule;
    const isDark = options?.isDark ?? true;

    const trimmed = code.trim();
    let data: any = { elements: [], appState: {} };

    if (trimmed) {
      try {
        data = JSON.parse(trimmed);
      } catch (e: any) {
        throw new Error(`Invalid Excalidraw JSON: ${e.message}`);
      }
    }

    const elements = Array.isArray(data) ? data : (data.elements || []);
    if (!elements || elements.length === 0) {
      const placeholder = document.createElement('div');
      placeholder.className = 'w-full py-8 text-center text-stone-500 italic text-sm';
      placeholder.textContent = 'Empty drawing. Click "Edit Drawing" above to sketch.';
      return {
        element: placeholder,
        title: 'Excalidraw Drawing',
      };
    }

    // Calculate bounding box
    let minX = Infinity;
    let minY = Infinity;
    let maxX = -Infinity;
    let maxY = -Infinity;

    for (const el of elements) {
      const x = el.x || 0;
      const y = el.y || 0;
      const w = el.width || 0;
      const h = el.height || 0;
      minX = Math.min(minX, x);
      minY = Math.min(minY, y);
      maxX = Math.max(maxX, x + w);
      maxY = Math.max(maxY, y + h);

      if (el.points && Array.isArray(el.points)) {
        for (const pt of el.points) {
          minX = Math.min(minX, x + pt[0]);
          minY = Math.min(minY, y + pt[1]);
          maxX = Math.max(maxX, x + pt[0]);
          maxY = Math.max(maxY, y + pt[1]);
        }
      }
    }

    const padding = 20;
    const width = Math.max(100, (maxX - minX) + padding * 2);
    const height = Math.max(60, (maxY - minY) + padding * 2);

    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', `${minX - padding} ${minY - padding} ${width} ${height}`);
    svg.setAttribute('width', `${width}`);
    svg.setAttribute('height', `${height}`);
    svg.style.maxWidth = '100%';
    svg.style.height = 'auto';

    const rc = rough.svg(svg);

    for (const el of elements) {
      const stroke = el.strokeColor || (isDark ? '#e2e8f0' : '#1e293b');
      const fill = el.backgroundColor === 'transparent' ? undefined : el.backgroundColor;
      const roughness = el.roughness ?? 1;
      const strokeWidth = el.strokeWidth ?? 2;

      const roughOpts: any = {
        stroke,
        strokeWidth,
        roughness,
      };
      if (fill && fill !== 'transparent') {
        roughOpts.fill = fill;
        roughOpts.fillStyle = el.fillStyle || 'hachure';
      }

      let node: SVGElement | null = null;
      if (el.type === 'rectangle') {
        node = rc.rectangle(el.x, el.y, el.width, el.height, roughOpts);
      } else if (el.type === 'ellipse') {
        node = rc.ellipse(el.x + el.width / 2, el.y + el.height / 2, el.width, el.height, roughOpts);
      } else if (el.type === 'line') {
        const p1 = el.points?.[0] || [0, 0];
        const p2 = el.points?.[1] || [el.width, el.height];
        node = rc.line(el.x + p1[0], el.y + p1[1], el.x + p2[0], el.y + p2[1], roughOpts);
      } else if (el.type === 'arrow') {
        const p1 = el.points?.[0] || [0, 0];
        const p2 = el.points?.[1] || [el.width, 0];
        const g = document.createElementNS('http://www.w3.org/2000/svg', 'g');
        const line = rc.line(el.x + p1[0], el.y + p1[1], el.x + p2[0], el.y + p2[1], roughOpts);
        g.appendChild(line);

        // Arrow head
        const angle = Math.atan2(p2[1] - p1[1], p2[0] - p1[0]);
        const headLen = 12;
        const h1x = el.x + p2[0] - headLen * Math.cos(angle - Math.PI / 6);
        const h1y = el.y + p2[1] - headLen * Math.sin(angle - Math.PI / 6);
        const h2x = el.x + p2[0] - headLen * Math.cos(angle + Math.PI / 6);
        const h2y = el.y + p2[1] - headLen * Math.sin(angle + Math.PI / 6);
        g.appendChild(rc.line(el.x + p2[0], el.y + p2[1], h1x, h1y, roughOpts));
        g.appendChild(rc.line(el.x + p2[0], el.y + p2[1], h2x, h2y, roughOpts));
        node = g;
      } else if (el.type === 'text') {
        const textNode = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        textNode.setAttribute('x', `${el.x}`);
        textNode.setAttribute('y', `${el.y + (el.fontSize || 16)}`);
        textNode.setAttribute('fill', stroke);
        textNode.setAttribute('font-family', 'inherit');
        textNode.setAttribute('font-size', `${el.fontSize || 16}px`);
        textNode.textContent = el.text || '';
        node = textNode;
      }

      if (node) {
        svg.appendChild(node);
      }
    }

    const wrapper = document.createElement('div');
    wrapper.className = 'w-full flex justify-center items-center overflow-x-auto py-2';
    wrapper.appendChild(svg);

    return {
      element: wrapper,
      copyContent: svg.outerHTML,
      copyType: 'svg',
      title: 'Excalidraw Drawing',
    };
  },
};
