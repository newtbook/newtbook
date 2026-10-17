import { writable, type Writable } from 'svelte/store';
import { getEvaluatedSetting, subscribeSettingChange } from '../stores/settings';

export type CodeblockRenderer = (container: HTMLElement, code: string) => void;
export type CustomViewRenderer = (container: HTMLElement) => void;

export interface ReadPageActionContext {
  readonly notebookId: string;
  readonly notePath: string;
  readonly title: string;
  readonly frontmatter: Record<string, any>;
  readonly body: string;
  readonly content: string;
}

export interface ReadWritePageActionContext extends ReadPageActionContext {
  /** Update frontmatter properties (merges patch, preserves formatting & saves) */
  updateFrontmatter: (
    patch: Record<string, any> | ((prev: Record<string, any>) => Record<string, any>)
  ) => Promise<void>;

  /** Update markdown body content */
  updateBody: (newBody: string) => Promise<void>;

  /** Replace the full note content */
  updateContent: (newContent: string) => Promise<void>;
}

export interface PageActionDefinition {
  id: string;
  pluginId?: string;
  label: string;
  icon?: string;
  access?: 'read' | 'readwrite';
  order?: number;
  isVisible?: (ctx: ReadPageActionContext) => boolean;
  run: (ctx: any) => void | Promise<void>;
}

export const pageActionsStore: Writable<PageActionDefinition[]> = writable([]);

class PluginRegistry {
  codeblockRenderers: Map<string, CodeblockRenderer> = new Map();
  customViews: Map<string, { title: string; render: CustomViewRenderer }> = new Map();
  pageActions: Map<string, PageActionDefinition> = new Map();

  constructor() {
    // Default built-in codeblock renderer: YouTube
    this.registerCodeblockRenderer('youtube', (container, code) => {
      container.innerHTML = '';
      const url = code.trim();
      let videoId = '';
      if (/^[\w-]{11}$/.test(url)) {
        videoId = url;
      } else {
        const match = url.match(/(?:youtu\.be\/|youtube\.com\/(?:embed\/|v\/|watch\?v=|watch\?.+&v=))([\w-]{11})/);
        if (match) videoId = match[1];
      }

      if (videoId) {
        const iframe = document.createElement('iframe');
        iframe.width = '100%';
        iframe.height = '315';
        iframe.src = `https://www.youtube-nocookie.com/embed/${videoId}`;
        iframe.title = 'YouTube video player';
        iframe.allow = 'accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture';
        iframe.allowFullscreen = true;
        iframe.className = 'rounded border border-[#383431] my-2';
        container.appendChild(iframe);
      } else {
        container.textContent = `Invalid YouTube URL: ${url}`;
        container.className = 'text-xs text-red-400 font-mono p-2 bg-red-900/20 border border-red-800 rounded';
      }
    });
  }

  registerCodeblockRenderer(lang: string, renderer: CodeblockRenderer) {
    this.codeblockRenderers.set(lang.toLowerCase(), renderer);
  }

  registerCustomView(id: string, title: string, render: CustomViewRenderer) {
    this.customViews.set(id, { title, render });
  }

  registerPageAction(pluginIdOrAction: string | PageActionDefinition, maybeAction?: PageActionDefinition) {
    let action: PageActionDefinition;
    if (typeof pluginIdOrAction === 'string' && maybeAction) {
      action = { ...maybeAction, pluginId: pluginIdOrAction };
    } else {
      action = pluginIdOrAction as PageActionDefinition;
    }
    this.pageActions.set(action.id, action);
    pageActionsStore.set(Array.from(this.pageActions.values()));
  }

  async loadInstalledPlugins() {
    try {
      const res = await fetch('/api/plugins');
      if (!res.ok) return;
      const plugins: Array<{ id: string; client_entry?: string }> = await res.json();
      for (const p of plugins) {
        if (p.client_entry) {
          const script = document.createElement('script');
          script.type = 'module';
          script.src = `/api/plugins/${p.id}/client.js`;
          document.head.appendChild(script);
        }
      }
    } catch (e) {
      console.error('Failed to load plugins:', e);
    }
  }
}

export async function executePageAction(
  action: PageActionDefinition,
  ctx: ReadWritePageActionContext,
  onNotify?: (message: string, type: 'info' | 'error' | 'success') => void
): Promise<void> {
  try {
    const access = action.access || 'read';
    if (access === 'readwrite') {
      await action.run(ctx);
    } else {
      const readCtx: ReadPageActionContext = {
        notebookId: ctx.notebookId,
        notePath: ctx.notePath,
        title: ctx.title,
        frontmatter: ctx.frontmatter,
        body: ctx.body,
        content: ctx.content,
      };
      await action.run(readCtx);
    }
  } catch (err: any) {
    const errorMsg = err?.message || String(err);
    console.error(`[Plugin ${action.id}] Page action error:`, err);
    if (onNotify) {
      onNotify(`Action "${action.label}" failed: ${errorMsg}`, 'error');
    }

    const pluginId = action.pluginId || action.id;
    try {
      await fetch(`/api/plugins/${encodeURIComponent(pluginId)}/logs`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          level: 'error',
          action_id: action.id,
          note_path: ctx.notePath,
          message: errorMsg,
          stack: err?.stack,
        }),
      });
    } catch (e) {
      // Ignore network reporting failure
    }
  }
}

export const pluginRegistry = new PluginRegistry();

// Expose on global window for plugin scripts
if (typeof window !== 'undefined') {
  (window as any).newtbook = {
    registerCodeblockRenderer: (lang: string, r: CodeblockRenderer) =>
      pluginRegistry.registerCodeblockRenderer(lang, r),
    registerCustomView: (id: string, title: string, r: CustomViewRenderer) =>
      pluginRegistry.registerCustomView(id, title, r),
    registerPageAction: (pluginIdOrAction: string | PageActionDefinition, maybeAction?: PageActionDefinition) =>
      pluginRegistry.registerPageAction(pluginIdOrAction, maybeAction),
    getSetting: (key: string, namespace?: string) => {
      return getEvaluatedSetting(key, namespace || 'core');
    },
    onSettingChange: (key: string, callback: (value: any, namespace?: string) => void) => {
      return subscribeSettingChange(key, callback);
    },
  };
}
