import type { DiagramEngineDefinition } from './registry';

let mermaidPromise: Promise<any> | null = null;
let currentTheme: 'dark' | 'default' = 'dark';
let mermaidInitialized = false;

function loadMermaid(): Promise<any> {
  if (mermaidPromise) return mermaidPromise;

  mermaidPromise = new Promise((resolve, reject) => {
    if ((window as any).mermaid) {
      resolve((window as any).mermaid);
      return;
    }

    const script = document.createElement('script');
    script.src = '/mermaid.min.js';
    script.async = true;
    script.onload = () => {
      if ((window as any).mermaid) {
        resolve((window as any).mermaid);
      } else {
        reject(new Error('Mermaid script loaded but window.mermaid is not defined'));
      }
    };
    script.onerror = () => reject(new Error('Failed to load /mermaid.min.js'));
    document.head.appendChild(script);
  });

  return mermaidPromise;
}

export const mermaidEngine: DiagramEngineDefinition = {
  id: 'mermaid',
  name: 'Mermaid',
  tags: ['mermaid'],
  render: async (code: string, container: HTMLElement, options) => {
    const mermaid = await loadMermaid();

    const isDark = options?.isDark ?? true;
    const targetTheme = isDark ? 'dark' : 'default';

    if (!mermaidInitialized || currentTheme !== targetTheme) {
      mermaid.initialize({
        startOnLoad: false,
        theme: targetTheme,
        securityLevel: 'loose',
        fontFamily: 'inherit',
      });
      mermaidInitialized = true;
      currentTheme = targetTheme;
    }

    const id = 'cm-mermaid-' + Math.random().toString(36).substring(2, 9);
    const { svg } = await mermaid.render(id, code.trim());

    const wrapper = document.createElement('div');
    wrapper.className = 'w-full flex justify-center items-center overflow-x-auto py-2';
    wrapper.innerHTML = svg;

    return {
      element: wrapper,
      copyContent: svg,
      copyType: 'svg',
      title: 'Mermaid Diagram',
    };
  },
};
