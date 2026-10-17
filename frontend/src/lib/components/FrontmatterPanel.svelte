<script lang="ts">
  import { EditorView, keymap, drawSelection, lineNumbers } from '@codemirror/view';
  import { EditorState } from '@codemirror/state';
  import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
  import { yaml } from '@codemirror/lang-yaml';
  import { syntaxHighlighting, HighlightStyle } from '@codemirror/language';
  import { tags as t } from '@lezer/highlight';
  import { load as parseYaml } from 'js-yaml';

  export let rawFrontmatter: string | undefined = undefined;
  export let noteTitle: string = '';
  export let createdAt: string | undefined = undefined;
  export let updatedAt: string | undefined = undefined;
  export let onChange: (newYaml: string) => void = () => {};
  export let onAddFrontmatter: () => void = () => {};

  let isOpen = true;
  export let isEditing = false;
  let editorView: EditorView | null = null;
  let isInternalUpdate = false;

  let lastNoteTitle = '';
  $: if (noteTitle !== lastNoteTitle) {
    lastNoteTitle = noteTitle;
    isEditing = false;
  }

  // Parse YAML for View mode and automatic summaries
  let parsed: Record<string, any> | null = null;
  let parseError = false;

  $: {
    if (rawFrontmatter != null && rawFrontmatter.trim().length > 0) {
      try {
        const loaded = parseYaml(rawFrontmatter);
        if (loaded && typeof loaded === 'object' && !Array.isArray(loaded)) {
          parsed = loaded as Record<string, any>;
          parseError = false;
        } else {
          parsed = null;
          parseError = false;
        }
      } catch (e) {
        parsed = null;
        parseError = true;
      }
    } else {
      parsed = null;
      parseError = false;
    }
  }

  // Derived metadata
  $: displayTitle = (parsed && parsed.title != null)
    ? String(parsed.title)
    : noteTitle;

  $: displayAuthor = (parsed && (parsed.author || parsed.by))
    ? String(parsed.author || parsed.by)
    : 'Unknown';

  $: displayCreated = (parsed && (parsed.created || parsed.date))
    ? String(parsed.created || parsed.date)
    : (createdAt || new Date().toISOString().slice(0, 10));

  $: displayUpdated = (parsed && (parsed.updated || parsed.modified))
    ? String(parsed.updated || parsed.modified)
    : (updatedAt || new Date().toISOString().replace('T', ' ').slice(0, 16));

  // Filter out title, created, and updated for View mode properties
  $: propertiesList = parsed
    ? Object.entries(parsed).filter(([k]) => {
        const lk = k.toLowerCase();
        return lk !== 'title' && lk !== 'created' && lk !== 'updated';
      })
    : [];

  const yamlHighlightStyle = HighlightStyle.define([
    { tag: t.propertyName, color: '#38bdf8', fontWeight: '600' },
    { tag: t.string, color: '#fbbf24' },
    { tag: t.number, color: '#f472b6' },
    { tag: t.bool, color: '#34d399' },
    { tag: t.null, color: '#a8a29e' },
    { tag: t.comment, color: '#78716c', fontStyle: 'italic' },
    { tag: t.punctuation, color: '#a8a29e' },
    { tag: t.operator, color: '#a8a29e' },
  ]);

  const yamlTheme = EditorView.theme({
    '&': {
      backgroundColor: '#191716',
      color: '#f5f5f4',
      fontSize: '12px',
      fontFamily: 'ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace',
    },
    '.cm-content': {
      padding: '8px 12px',
      lineHeight: '1.6',
      caretColor: '#10b981',
    },
    '.cm-cursor, .cm-cursor-primary': {
      borderLeftColor: '#10b981 !important',
      borderLeftWidth: '2px !important',
    },
    '&.cm-focused .cm-selectionBackground, .cm-selectionBackground': {
      backgroundColor: '#383431 !important',
    },
    '.cm-activeLine': {
      backgroundColor: '#201d1b',
    },
    '.cm-gutters': {
      backgroundColor: '#191716',
      color: '#78716c',
      borderRight: '1px solid #292524',
    },
    '.cm-lineNumbers .cm-gutterElement': {
      paddingLeft: '8px',
      paddingRight: '8px',
    },
  });

  // Strip automatic fields (created, updated) so they cannot be manually edited in the editor
  function getEditableYaml(yamlStr: string): string {
    return yamlStr
      .split('\n')
      .filter((line) => !line.match(/^(created|updated):\s*/i))
      .join('\n');
  }

  function setupYamlEditor(node: HTMLElement) {
    const editableContent = getEditableYaml(rawFrontmatter || '');
    const state = EditorState.create({
      doc: editableContent,
      extensions: [
        yaml(),
        syntaxHighlighting(yamlHighlightStyle),
        history(),
        keymap.of([...defaultKeymap, ...historyKeymap]),
        drawSelection(),
        lineNumbers(),
        EditorView.lineWrapping,
        yamlTheme,
        EditorView.updateListener.of((update) => {
          if (update.docChanged && !isInternalUpdate) {
            const val = update.state.doc.toString();
            onChange(val);
          }
        }),
      ],
    });

    editorView = new EditorView({
      state,
      parent: node,
    });

    return {
      update(newDoc: string) {
        const editableNew = getEditableYaml(newDoc || '');
        if (editorView && editableNew !== editorView.state.doc.toString()) {
          isInternalUpdate = true;
          editorView.dispatch({
            changes: { from: 0, to: editorView.state.doc.length, insert: editableNew },
          });
          isInternalUpdate = false;
        }
      },
      destroy() {
        if (editorView) {
          editorView.destroy();
          editorView = null;
        }
      },
    };
  }

  function toggleEdit() {
    isEditing = !isEditing;
    if (isEditing) {
      isOpen = true;
      // If rawFrontmatter is missing title, add it so the title shows in the panel when editing
      if (rawFrontmatter != null && (!parsed || parsed.title == null)) {
        const titleLine = `title: ${displayTitle}\n`;
        const updated = rawFrontmatter.trim().length > 0 ? `${titleLine}${rawFrontmatter}` : titleLine;
        onChange(updated);
      }
    }
  }
</script>

{#if rawFrontmatter != null}
  <!-- Frontmatter Panel -->

  <!-- Frontmatter Panel -->
  <div class="mb-5 border border-[#383431] rounded-lg bg-[#201d1b] text-xs shadow-sm overflow-hidden">
    <!-- Panel Header Bar -->
    <div class="w-full flex items-center justify-between px-3 py-2 bg-[#292524] text-[#a8a29e] select-none">
      <button
        type="button"
        class="flex items-center gap-2 hover:text-[#f5f5f4] transition-colors cursor-pointer text-left"
        on:click={() => (isOpen = !isOpen)}
      >
        <span class="text-sm">📋</span>
        <span class="font-semibold text-xs tracking-wide text-[#e7e5e4]">frontmatter</span>
        {#if isEditing}
          <span class="text-[10px] text-emerald-400 font-mono bg-emerald-950/60 border border-emerald-800/60 px-1.5 py-0.2 rounded">
            editing
          </span>
        {/if}
      </button>

      <div class="flex items-center gap-2">
        <!-- Edit / View Toggle Button -->
        <button
          type="button"
          class="px-2.5 py-1 text-[11px] font-medium rounded bg-[#383431] hover:bg-[#44403c] text-[#d6d3d1] hover:text-[#fafaf9] transition-colors cursor-pointer flex items-center gap-1.5 border border-[#44403c]"
          on:click={toggleEdit}
          title={isEditing ? 'Switch to View mode' : 'Switch to Edit mode'}
        >
          {#if isEditing}
            <span>👁️</span> <span>View</span>
          {:else}
            <span>✏️</span> <span>Edit</span>
          {/if}
        </button>

        <!-- Hide / Show Accordion Toggle -->
        <button
          type="button"
          class="px-2 py-1 text-[10px] font-mono uppercase text-[#78716c] hover:text-[#d6d3d1] transition-colors cursor-pointer"
          on:click={() => (isOpen = !isOpen)}
        >
          {isOpen ? 'Hide' : 'Show'}
        </button>
      </div>
    </div>

    <!-- One-line Summary when Hidden -->
    {#if !isOpen}
      <div class="px-3 py-2 bg-[#1c1917] border-t border-[#383431]/60 flex items-center gap-3 text-[11px] text-[#a8a29e] select-none flex-wrap">
        <span class="flex items-center gap-1.5">
          <span class="text-[#78716c]">Author:</span>
          <span class="text-[#d6d3d1] font-medium">{displayAuthor}</span>
        </span>
        <span class="text-[#44403c]">•</span>
        <span class="flex items-center gap-1.5">
          <span class="text-[#78716c]">Created:</span>
          <span class="text-[#d6d3d1] font-mono">{displayCreated}</span>
        </span>
        <span class="text-[#44403c]">•</span>
        <span class="flex items-center gap-1.5">
          <span class="text-[#78716c]">Updated:</span>
          <span class="text-[#d6d3d1] font-mono">{displayUpdated}</span>
        </span>
      </div>
    {/if}

    <!-- Panel Content when Open -->
    {#if isOpen}
      {#if isEditing}
        <!-- Edit Mode: Read-only Automatic Timestamps Banner + YAML CodeMirror Editor -->
        <div class="border-t border-[#383431]">
          <div class="px-3 py-1.5 bg-[#171514] border-b border-[#292524] flex items-center justify-between text-[11px] text-[#78716c]">
            <div class="flex items-center gap-3 flex-wrap">
              <span>📅 Created: <span class="text-[#d6d3d1] font-mono">{displayCreated}</span></span>
              <span class="text-[#383431]">•</span>
              <span>🕒 Updated: <span class="text-[#d6d3d1] font-mono">{displayUpdated}</span></span>
            </div>
            <span class="text-[9px] uppercase font-mono text-emerald-400 bg-emerald-950/60 border border-emerald-800/60 px-1.5 py-0.2 rounded ml-auto">
              🔒 automatic (not editable)
            </span>
          </div>

          <div class="overflow-hidden">
            <div use:setupYamlEditor={rawFrontmatter || ''}></div>
          </div>
        </div>
      {:else}
        <!-- View Mode: Parsed Properties (title shown above) -->
        <div class="p-2 space-y-1 bg-[#201d1b] border-t border-[#383431]">
          {#if parseError}
            <div class="p-2 text-rose-400 text-[11px] font-mono bg-rose-950/30 rounded border border-rose-900/40 mb-2">
              ⚠️ YAML Syntax Warning: Could not parse frontmatter as structured properties.
            </div>
            <pre class="p-2 font-mono text-[#d6d3d1] whitespace-pre-wrap overflow-x-auto text-[11px] leading-relaxed">{rawFrontmatter}</pre>
          {:else}
            <!-- Automatic Timestamps row in View Mode -->
            <div class="flex items-center gap-3 py-1.5 px-2 rounded bg-[#171514]/60 border border-[#2e2a28] mb-1">
              <span class="w-24 flex-shrink-0 text-[#78716c] font-medium font-mono text-[11px] flex items-center gap-1.5">
                <span>🕒</span> timestamps
              </span>
              <div class="flex items-center gap-3 text-[11px] font-mono text-[#a8a29e] flex-1 flex-wrap">
                <span>Created: <span class="text-[#d6d3d1]">{displayCreated}</span></span>
                <span class="text-[#383431]">•</span>
                <span>Updated: <span class="text-[#d6d3d1]">{displayUpdated}</span></span>
                <span class="text-[9px] uppercase font-mono text-emerald-400 bg-emerald-950/60 border border-emerald-800/60 px-1 py-0.2 rounded ml-auto">
                  automatic
                </span>
              </div>
            </div>

            {#if propertiesList.length === 0}
              <div class="py-2 px-2 text-[#78716c] italic text-[11px] flex items-center justify-between">
                <span>No additional frontmatter properties</span>
                <button
                  type="button"
                  class="text-emerald-400 hover:text-emerald-300 underline cursor-pointer text-[11px]"
                  on:click={toggleEdit}
                >
                  + Add properties
                </button>
              </div>
            {:else}
              {#each propertiesList as [key, val]}
                {#if key.toLowerCase() === 'tags'}
                  <div class="flex items-center gap-3 py-1.5 px-2 rounded hover:bg-[#252220] transition-colors">
                    <span class="w-24 flex-shrink-0 text-[#78716c] font-medium font-mono text-[11px] flex items-center gap-1.5">
                      <span>🏷️</span> tags
                    </span>
                    <div class="flex flex-wrap gap-1.5 flex-1">
                      {#if Array.isArray(val)}
                        {#each val as tag}
                          <span class="bg-[#292524] text-emerald-400 px-2 py-0.5 rounded text-[11px] font-mono border border-[#383431]">
                            #{tag}
                          </span>
                        {/each}
                      {:else if typeof val === 'string'}
                        <span class="bg-[#292524] text-emerald-400 px-2 py-0.5 rounded text-[11px] font-mono border border-[#383431]">
                          #{val}
                        </span>
                      {/if}
                    </div>
                  </div>
                {:else if key.toLowerCase() === 'aliases'}
                  <div class="flex items-center gap-3 py-1.5 px-2 rounded hover:bg-[#252220] transition-colors">
                    <span class="w-24 flex-shrink-0 text-[#78716c] font-medium font-mono text-[11px] flex items-center gap-1.5">
                      <span>🔗</span> aliases
                    </span>
                    <div class="flex flex-wrap gap-1.5 flex-1">
                      {#if Array.isArray(val)}
                        {#each val as alias}
                          <span class="bg-[#292524] text-sky-400 px-2 py-0.5 rounded text-[11px] font-mono border border-[#383431]">
                            {alias}
                          </span>
                        {/each}
                      {:else if typeof val === 'string'}
                        <span class="bg-[#292524] text-sky-400 px-2 py-0.5 rounded text-[11px] font-mono border border-[#383431]">
                          {val}
                        </span>
                      {/if}
                    </div>
                  </div>
                {:else}
                  <div class="flex items-start gap-3 py-1.5 px-2 rounded hover:bg-[#252220] transition-colors">
                    <span class="w-24 flex-shrink-0 text-[#78716c] font-medium font-mono text-[11px]">{key}</span>
                    <span class="text-[#d6d3d1] font-mono text-[11px] flex-1 break-all">
                      {#if typeof val === 'boolean'}
                        <span class={val ? 'text-emerald-400 font-semibold' : 'text-rose-400 font-semibold'}>
                          {val ? 'true' : 'false'}
                        </span>
                      {:else if Array.isArray(val)}
                        {val.join(', ')}
                      {:else if typeof val === 'object' && val !== null}
                        {JSON.stringify(val)}
                      {:else}
                        {val}
                      {/if}
                    </span>
                  </div>
                {/if}
              {/each}
            {/if}
          {/if}
        </div>
      {/if}
    {/if}
  </div>
{:else}
  <!-- If note has no frontmatter, show clean "+ frontmatter" action -->
  <div class="mb-5">
    <button
      type="button"
      class="text-xs px-2.5 py-1 rounded bg-[#201d1b] border border-[#383431] text-[#a8a29e] hover:text-[#f5f5f4] hover:border-emerald-500/50 transition-colors flex items-center gap-1.5 cursor-pointer"
      on:click={onAddFrontmatter}
      title="Add frontmatter to this note"
    >
      <span>📋</span>
      <span>+ frontmatter</span>
    </button>
  </div>
{/if}
