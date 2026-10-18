<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { ResolvedNotebook, SettingDefinition } from '../types';
  import {
    settings,
    settingsSchemas,
    globalSettings,
    notebookOverrides,
    refreshSettings,
    notifySettingChange,
  } from '../stores/settings';
  import { updateSetting } from '../api';

  export let isOpen = false;
  export let activeNotebook: ResolvedNotebook | null = null;
  export let onClose: () => void;

  let activeScope: 'global' | 'notebook' = 'global';
  let activeNamespace = 'core';
  let savingKey = '';
  let saveMessage = '';
  let copiedSnippet: string | null = null;

  $: namespaces = Array.from(new Set($settingsSchemas.map((s) => s.namespace))).sort((a, b) => {
    if (a === 'core') return -1;
    if (b === 'core') return 1;
    if (a === 'mcp') return -1;
    if (b === 'mcp') return 1;
    return a.localeCompare(b);
  });
  $: currentSchemas = $settingsSchemas.filter((s) => s.namespace === activeNamespace);

  $: mcpEndpointUrl = typeof window !== 'undefined' ? `${window.location.origin}/mcp` : 'http://localhost:8080/mcp';
  $: claudeConfigSnippet = JSON.stringify(
    {
      mcpServers: {
        newtbook: {
          url: mcpEndpointUrl,
        },
      },
    },
    null,
    2
  );
  $: cursorConfigSnippet = JSON.stringify(
    {
      name: 'newtbook',
      type: 'sse',
      url: mcpEndpointUrl,
    },
    null,
    2
  );

  async function copyToClipboard(text: string, snippetId: string) {
    try {
      await navigator.clipboard.writeText(text);
      copiedSnippet = snippetId;
      setTimeout(() => {
        if (copiedSnippet === snippetId) copiedSnippet = null;
      }, 2000);
    } catch (err) {
      console.error('Failed to copy to clipboard', err);
    }
  }

  function getNamespaceTitle(ns: string): string {
    if (ns === 'core') return 'Core Editor & Git';
    if (ns === 'mcp') return '🤖 MCP Server';
    const found = $settingsSchemas.find((s) => s.namespace === ns);
    return `Plugin: ${found?.namespace || ns}`;
  }

  async function handleValueChange(schema: SettingDefinition, newValue: any) {
    savingKey = `${schema.namespace}.${schema.key}`;
    saveMessage = 'Saving...';
    try {
      const target_scope = activeScope;
      const notebook_id = target_scope === 'notebook' && activeNotebook ? activeNotebook.id : undefined;

      const res = await updateSetting({
        target_scope,
        notebook_id,
        namespace: schema.namespace,
        key: schema.key,
        value: newValue,
      });

      notifySettingChange(schema.namespace, schema.key, res.evaluated_value);
      if (activeNotebook) {
        await refreshSettings(activeNotebook.id);
      } else {
        await refreshSettings();
      }
      saveMessage = 'Saved';
      setTimeout(() => {
        saveMessage = '';
        savingKey = '';
      }, 1500);
    } catch (err: any) {
      saveMessage = `Error: ${err.message || 'Failed to save'}`;
      setTimeout(() => {
        saveMessage = '';
        savingKey = '';
      }, 3000);
    }
  }

  async function resetOverride(schema: SettingDefinition) {
    await handleValueChange(schema, null);
  }

  function getGlobalValue(schema: SettingDefinition): any {
    return $globalSettings[schema.namespace]?.[schema.key] ?? schema.default;
  }

  function getNotebookOverrideValue(schema: SettingDefinition): any {
    return $notebookOverrides[schema.namespace]?.[schema.key];
  }

  function hasOverride(schema: SettingDefinition): boolean {
    return $notebookOverrides[schema.namespace]?.[schema.key] !== undefined;
  }
</script>

{#if isOpen}
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 backdrop-blur-xs p-4">
    <div
      class="bg-[#1c1a19] border border-[#383431] rounded-xl shadow-2xl w-full max-w-3xl max-h-[85vh] flex flex-col overflow-hidden text-[#e6e4e2]"
    >
      <!-- Header -->
      <div class="flex items-center justify-between px-6 py-4 border-b border-[#383431] bg-[#161413]">
        <div class="flex items-center gap-3">
          <span class="text-xl">⚙️</span>
          <h2 class="text-lg font-semibold tracking-wide text-stone-100">Settings</h2>
        </div>
        <button
          class="text-stone-400 hover:text-stone-100 p-1 rounded-md hover:bg-stone-800 transition-colors"
          on:click={onClose}
          aria-label="Close"
        >
          ✕
        </button>
      </div>

      <!-- Scope Switcher Tabs -->
      <div class="flex items-center gap-2 px-6 pt-3 pb-2 border-b border-[#2d2927] bg-[#1a1817]">
        <button
          class="px-4 py-1.5 rounded-lg text-xs font-medium transition-colors {activeScope === 'global'
            ? 'bg-emerald-600 text-white font-semibold'
            : 'text-stone-400 hover:text-stone-200 hover:bg-stone-800'}"
          on:click={() => (activeScope = 'global')}
        >
          🌐 Global Settings
        </button>
        {#if activeNotebook}
          <button
            class="px-4 py-1.5 rounded-lg text-xs font-medium transition-colors {activeScope === 'notebook'
              ? 'bg-emerald-600 text-white font-semibold'
              : 'text-stone-400 hover:text-stone-200 hover:bg-stone-800'}"
            on:click={() => (activeScope = 'notebook')}
          >
            📓 Notebook Overrides ({activeNotebook.name})
          </button>
        {/if}
      </div>

      <!-- Main Body -->
      <div class="flex flex-1 overflow-hidden">
        <!-- Namespace Sidebar -->
        <div class="w-48 border-r border-[#2d2927] p-3 flex flex-col gap-1 overflow-y-auto bg-[#141211]">
          {#each namespaces as ns}
            <button
              class="w-full text-left px-3 py-2 rounded-lg text-xs font-medium transition-colors {activeNamespace === ns
                ? 'bg-[#2d2927] text-emerald-400 font-semibold'
                : 'text-stone-400 hover:text-stone-200 hover:bg-stone-800/50'}"
              on:click={() => (activeNamespace = ns)}
            >
              {getNamespaceTitle(ns)}
            </button>
          {/each}
        </div>

        <!-- Setting Items Container -->
        <div class="flex-1 p-6 overflow-y-auto flex flex-col gap-6">
          {#if activeNamespace === 'mcp'}
            <!-- MCP Connection & Status Card -->
            <div class="flex flex-col gap-4 p-5 rounded-xl bg-[#221f1d] border border-emerald-500/30">
              <div class="flex items-center justify-between">
                <div class="flex items-center gap-2.5">
                  <span class="inline-block w-2.5 h-2.5 rounded-full bg-emerald-400"></span>
                  <span class="text-xs font-semibold text-emerald-400 uppercase tracking-wider">MCP Server Active</span>
                  <span class="text-[11px] font-mono text-stone-400 bg-stone-800/80 px-2 py-0.5 rounded border border-stone-700/50">
                    SSE Protocol v2024-11-05
                  </span>
                </div>
                <button
                  class="text-xs px-2.5 py-1 rounded bg-stone-700 hover:bg-stone-600 text-stone-200 transition-colors flex items-center gap-1.5 cursor-pointer"
                  on:click={() => copyToClipboard(mcpEndpointUrl, 'url')}
                >
                  <span>{copiedSnippet === 'url' ? '✓ Copied URL' : '📋 Copy URL'}</span>
                </button>
              </div>

              <div>
                <label class="text-[11px] text-stone-400 font-medium uppercase tracking-wider block mb-1">
                  SSE Endpoint URL
                </label>
                <div class="p-2.5 rounded-lg bg-[#161413] border border-stone-800 font-mono text-xs text-emerald-300 break-all select-all">
                  {mcpEndpointUrl}
                </div>
              </div>

              <!-- Client Setup Guides -->
              <div class="flex flex-col gap-3 pt-2 border-t border-[#383431]/60">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-medium text-stone-200">Claude Desktop Config (claude_desktop_config.json):</span>
                  <button
                    class="text-[11px] px-2.5 py-0.5 rounded bg-stone-800 hover:bg-stone-700 text-stone-300 border border-stone-700 transition-colors cursor-pointer"
                    on:click={() => copyToClipboard(claudeConfigSnippet, 'claude')}
                  >
                    {copiedSnippet === 'claude' ? '✓ Copied' : 'Copy JSON'}
                  </button>
                </div>
                <pre class="p-3 rounded-lg bg-[#141211] border border-stone-800 text-[11px] font-mono text-stone-300 overflow-x-auto select-all">{claudeConfigSnippet}</pre>

                <div class="flex items-center justify-between mt-2">
                  <span class="text-xs font-medium text-stone-200">Cursor / Generic SSE Client:</span>
                  <button
                    class="text-[11px] px-2.5 py-0.5 rounded bg-stone-800 hover:bg-stone-700 text-stone-300 border border-stone-700 transition-colors cursor-pointer"
                    on:click={() => copyToClipboard(cursorConfigSnippet, 'cursor')}
                  >
                    {copiedSnippet === 'cursor' ? '✓ Copied' : 'Copy JSON'}
                  </button>
                </div>
                <pre class="p-3 rounded-lg bg-[#141211] border border-stone-800 text-[11px] font-mono text-stone-300 overflow-x-auto select-all">{cursorConfigSnippet}</pre>
              </div>
            </div>

            <div class="text-xs font-semibold uppercase tracking-wider text-stone-400 pt-2 border-t border-[#383431]/40">
              Customization Options
            </div>
          {/if}

          {#if currentSchemas.length === 0}
            <div class="text-sm text-stone-500 py-8 text-center">No settings configured for this category.</div>
          {:else}
            {#each currentSchemas as schema}
              <div class="flex flex-col gap-2 p-4 rounded-lg bg-[#221f1d] border border-[#383431]/60">
                <div class="flex items-start justify-between gap-4">
                  <div>
                    <div class="flex items-center gap-2">
                      <h4 class="text-sm font-semibold text-stone-100">{schema.label}</h4>
                      {#if schema.scope === 'global_only'}
                        <span class="text-[10px] uppercase font-mono px-1.5 py-0.5 rounded bg-blue-900/30 text-blue-400 border border-blue-800/50">
                          Global Only
                        </span>
                      {:else if schema.scope === 'project_only'}
                        <span class="text-[10px] uppercase font-mono px-1.5 py-0.5 rounded bg-purple-900/30 text-purple-400 border border-purple-800/50">
                          Notebook Only
                        </span>
                      {:else}
                        <span class="text-[10px] uppercase font-mono px-1.5 py-0.5 rounded bg-amber-900/30 text-amber-400 border border-amber-800/50">
                          Overridable
                        </span>
                      {/if}
                    </div>
                    <p class="text-xs text-stone-400 mt-1">{schema.description}</p>
                  </div>

                  <!-- Inheritance / Override Action Info -->
                  {#if activeScope === 'notebook' && schema.scope === 'global_with_override'}
                    {#if hasOverride(schema)}
                      <button
                        class="text-xs px-2.5 py-1 rounded bg-stone-700 hover:bg-stone-600 text-stone-200 transition-colors"
                        on:click={() => resetOverride(schema)}
                      >
                        Reset to Global ({getGlobalValue(schema)})
                      </button>
                    {:else}
                      <span class="text-[11px] text-stone-500 italic">
                        Inheriting Global ({getGlobalValue(schema)})
                      </span>
                    {/if}
                  {/if}
                </div>

                <!-- Input Controls -->
                <div class="mt-2">
                  {#if activeScope === 'global' && schema.scope === 'project_only'}
                    <div class="text-xs text-stone-500 italic">
                      This option is notebook-specific and can only be customized inside a notebook.
                    </div>
                  {:else if activeScope === 'notebook' && schema.scope === 'global_only'}
                    <div class="text-xs text-stone-500 italic">
                      This option is global-only and cannot be overridden for individual notebooks.
                    </div>
                  {:else}
                    <!-- Dynamic Controls based on type -->
                    {#if schema.type === 'boolean'}
                      <label class="flex items-center gap-3 cursor-pointer">
                        <input
                          type="checkbox"
                          class="w-4 h-4 rounded text-emerald-500 bg-stone-800 border-stone-600 focus:ring-emerald-500"
                          checked={activeScope === 'notebook'
                            ? (hasOverride(schema) ? getNotebookOverrideValue(schema) : getGlobalValue(schema))
                            : getGlobalValue(schema)}
                          on:change={(e) => handleValueChange(schema, e.currentTarget.checked)}
                        />
                        <span class="text-xs text-stone-300">
                          {activeScope === 'notebook' && !hasOverride(schema) ? 'Enable Override' : 'Enabled'}
                        </span>
                      </label>
                    {:else if schema.type === 'number'}
                      <div class="flex items-center gap-3 max-w-xs">
                        <input
                          type="number"
                          min={schema.min}
                          max={schema.max}
                          class="w-32 px-3 py-1.5 rounded bg-[#161413] border border-stone-700 text-xs text-stone-100 focus:border-emerald-500 focus:outline-hidden"
                          value={activeScope === 'notebook'
                            ? (hasOverride(schema) ? getNotebookOverrideValue(schema) : getGlobalValue(schema))
                            : getGlobalValue(schema)}
                          on:change={(e) => handleValueChange(schema, parseFloat(e.currentTarget.value))}
                        />
                        {#if schema.min !== undefined || schema.max !== undefined}
                          <span class="text-[10px] text-stone-500">
                            ({schema.min ?? ''} - {schema.max ?? ''})
                          </span>
                        {/if}
                      </div>
                    {:else if schema.type === 'select' && schema.options}
                      <select
                        class="px-3 py-1.5 rounded bg-[#161413] border border-stone-700 text-xs text-stone-100 focus:border-emerald-500 focus:outline-hidden"
                        value={activeScope === 'notebook'
                          ? (hasOverride(schema) ? getNotebookOverrideValue(schema) : getGlobalValue(schema))
                          : getGlobalValue(schema)}
                        on:change={(e) => handleValueChange(schema, e.currentTarget.value)}
                      >
                        {#each schema.options as opt}
                          <option value={opt.value}>{opt.label}</option>
                        {/each}
                      </select>
                    {:else}
                      <input
                        type="text"
                        class="w-full max-w-md px-3 py-1.5 rounded bg-[#161413] border border-stone-700 text-xs text-stone-100 focus:border-emerald-500 focus:outline-hidden"
                        value={activeScope === 'notebook'
                          ? (hasOverride(schema) ? getNotebookOverrideValue(schema) : getGlobalValue(schema))
                          : getGlobalValue(schema)}
                        on:change={(e) => handleValueChange(schema, e.currentTarget.value)}
                      />
                    {/if}
                  {/if}
                </div>
              </div>
            {/each}
          {/if}
        </div>
      </div>

      <!-- Footer -->
      <div class="flex items-center justify-between px-6 py-3 border-t border-[#383431] bg-[#161413] text-xs">
        <div>
          {#if saveMessage}
            <span class="text-emerald-400 font-mono">{saveMessage}</span>
          {:else}
            <span class="text-stone-500">Changes are automatically saved and synced live.</span>
          {/if}
        </div>
        <button
          class="px-4 py-1.5 rounded-lg bg-stone-700 hover:bg-stone-600 text-stone-200 font-medium transition-colors"
          on:click={onClose}
        >
          Done
        </button>
      </div>
    </div>
  </div>
{/if}
