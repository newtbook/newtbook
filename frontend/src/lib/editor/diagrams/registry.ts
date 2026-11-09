export interface DiagramRenderResult {
  element: HTMLElement;
  copyContent?: string | Blob;
  copyType?: 'text' | 'svg' | 'image/png';
  title?: string;
}

export type DiagramRendererFn = (
  code: string,
  container: HTMLElement,
  options?: { isDark?: boolean }
) => Promise<DiagramRenderResult>;

export interface DiagramEngineDefinition {
  id: string;
  name: string;
  tags: string[];
  supportsWhiteboard?: boolean;
  render: DiagramRendererFn;
}

const registry = new Map<string, () => Promise<DiagramEngineDefinition>>();

export function registerDiagramEngine(
  tag: string,
  loader: () => Promise<DiagramEngineDefinition>
) {
  registry.set(tag.toLowerCase(), loader);
}

export function isDiagramLanguage(lang: string): boolean {
  return registry.has(lang.toLowerCase());
}

export async function getDiagramEngine(lang: string): Promise<DiagramEngineDefinition | null> {
  const loader = registry.get(lang.toLowerCase());
  if (!loader) return null;
  return await loader();
}

// Register lazy loaders for supported engines
registerDiagramEngine('mermaid', async () => {
  const mod = await import('./mermaidRenderer');
  return mod.mermaidEngine;
});

registerDiagramEngine('dot', async () => {
  const mod = await import('./graphvizRenderer');
  return mod.graphvizEngine;
});
registerDiagramEngine('graphviz', async () => {
  const mod = await import('./graphvizRenderer');
  return mod.graphvizEngine;
});

registerDiagramEngine('chart', async () => {
  const mod = await import('./chartRenderer');
  return mod.chartEngine;
});

registerDiagramEngine('excalidraw', async () => {
  const mod = await import('./excalidrawRenderer');
  return mod.excalidrawEngine;
});
