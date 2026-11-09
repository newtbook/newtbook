import type { DiagramEngineDefinition } from './registry';

export const excalidrawEngine: DiagramEngineDefinition = {
  id: 'excalidraw',
  name: 'Excalidraw',
  tags: ['excalidraw'],
  supportsWhiteboard: true,
  render: async (code: string, container: HTMLElement, options) => {
    const { exportToSvg } = await import('@excalidraw/utils');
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
    const appState = data.appState || {};

    if (!elements || elements.length === 0) {
      const placeholder = document.createElement('div');
      placeholder.className = 'w-full py-8 text-center text-stone-500 italic text-sm';
      placeholder.textContent = 'Empty drawing. Click "Edit Drawing" above to sketch.';
      return {
        element: placeholder,
        title: 'Excalidraw Drawing',
      };
    }

    const svg: SVGSVGElement = await exportToSvg({
      elements,
      appState: {
        ...appState,
        theme: isDark ? 'dark' : 'light',
        exportWithDarkMode: isDark,
        exportBackground: false,
        viewBackgroundColor: 'transparent',
      },
      files: data.files || {},
    });

    svg.style.maxWidth = '100%';
    svg.style.height = 'auto';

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
