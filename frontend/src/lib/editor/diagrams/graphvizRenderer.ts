import type { DiagramEngineDefinition } from './registry';

let graphvizInstance: any = null;

export const graphvizEngine: DiagramEngineDefinition = {
  id: 'graphviz',
  name: 'Graphviz',
  tags: ['dot', 'graphviz'],
  render: async (code: string, container: HTMLElement, options) => {
    const isDark = options?.isDark ?? true;

    if (!graphvizInstance) {
      const { Graphviz } = await import('@hpcc-js/wasm-graphviz');
      graphvizInstance = await Graphviz.load();
    }

    let dotSrc = code.trim();

    // If dark mode and graph doesn't explicitly specify bgcolor, inject styling attributes
    if (isDark) {
      // Ensure transparent background if not set
      if (!dotSrc.includes('bgcolor')) {
        dotSrc = dotSrc.replace(/(\b(?:di)?graph\s+[^{]*\{)/i, '$1\n  bgcolor="transparent";\n  node [fontcolor="#e2e8f0", color="#64748b"];\n  edge [fontcolor="#94a3b8", color="#64748b"];');
      }
    }

    const svg = graphvizInstance.dot(dotSrc);

    const wrapper = document.createElement('div');
    wrapper.className = 'w-full flex justify-center items-center overflow-x-auto py-2';
    wrapper.innerHTML = svg;

    return {
      element: wrapper,
      copyContent: svg,
      copyType: 'svg',
      title: 'Graphviz DOT Graph',
    };
  },
};
