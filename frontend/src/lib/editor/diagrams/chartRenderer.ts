import type { DiagramEngineDefinition } from './registry';
import { load as parseYaml } from 'js-yaml';

export const chartEngine: DiagramEngineDefinition = {
  id: 'chart',
  name: 'Chart.js',
  tags: ['chart'],
  render: async (code: string, container: HTMLElement, options) => {
    const { Chart, registerables } = await import('chart.js');
    Chart.register(...registerables);

    const isDark = options?.isDark ?? true;

    // Parse YAML or JSON config
    const trimmed = code.trim();
    let config: any;
    try {
      config = parseYaml(trimmed);
    } catch (e: any) {
      throw new Error(`Invalid Chart YAML/JSON: ${e.message}`);
    }

    if (!config || typeof config !== 'object') {
      throw new Error('Chart configuration must be a valid YAML or JSON object with "type" and "data".');
    }

    // Adapt chart defaults for theme
    const textColor = isDark ? '#cbd5e1' : '#334155';
    const gridColor = isDark ? 'rgba(255, 255, 255, 0.1)' : 'rgba(0, 0, 0, 0.1)';

    config.options = config.options || {};
    config.options.responsive = true;
    config.options.maintainAspectRatio = false;

    // Set scales colors if present
    if (config.options.scales) {
      for (const scaleKey of Object.keys(config.options.scales)) {
        const scale = config.options.scales[scaleKey];
        scale.ticks = scale.ticks || {};
        scale.ticks.color = scale.ticks.color || textColor;
        scale.grid = scale.grid || {};
        scale.grid.color = scale.grid.color || gridColor;
      }
    }

    // Set plugins colors if present
    config.options.plugins = config.options.plugins || {};
    config.options.plugins.legend = config.options.plugins.legend || {};
    config.options.plugins.legend.labels = config.options.plugins.legend.labels || {};
    config.options.plugins.legend.labels.color = config.options.plugins.legend.labels.color || textColor;

    const wrapper = document.createElement('div');
    wrapper.className = 'w-full relative py-2 flex justify-center items-center';
    wrapper.style.height = config.options?.height ? `${config.options.height}px` : '320px';

    const canvas = document.createElement('canvas');
    wrapper.appendChild(canvas);

    const chartInstance = new Chart(canvas, config);

    return {
      element: wrapper,
      copyContent: chartInstance.toBase64Image(),
      copyType: 'image/png',
      title: 'Chart',
    };
  },
};
