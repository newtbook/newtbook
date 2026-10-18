<script lang="ts">
  import type { FileNode, ResolvedNotebook, TagSummary } from '../types';

  export let notebooks: ResolvedNotebook[] = [];
  export let activeNotebookId: string = '';
  export let fileTree: FileNode[] = [];
  export let activeNotePath: string = '';
  export let tags: TagSummary[] = [];
  export let selectedTags: string[] = [];
  export let onSelectNotebook: (id: string) => void;
  export let onSelectNote: (path: string) => void;
  export let onCreateNote: (name: string) => void;
  export let onAddNotebook: (name: string, path: string) => void;
  export let onToggleTag: (tag: string) => void = () => {};
  export let onClearTags: () => void = () => {};
  export let onOpenSettings: () => void = () => {};

  let isFilesOpen = true;
  let isTagsOpen = true;

  let newNoteName = '';
  let showNewNoteModal = false;

  let newVaultName = '';
  let newVaultPath = '';
  let showNewVaultModal = false;

  function handleCreateNote() {
    if (!newNoteName.trim()) return;
    let name = newNoteName.trim();
    if (!name.endsWith('.md')) name += '.md';
    onCreateNote(name);
    newNoteName = '';
    showNewNoteModal = false;
  }

  function handleAddVault() {
    if (!newVaultName.trim() || !newVaultPath.trim()) return;
    onAddNotebook(newVaultName.trim(), newVaultPath.trim());
    newVaultName = '';
    newVaultPath = '';
    showNewVaultModal = false;
  }
</script>

<aside class="w-64 bg-[#201d1b] border-r border-[#383431] flex flex-col h-full select-none">
  <!-- Notebook Selector -->
  <div class="p-3 border-b border-[#383431] flex flex-col gap-2">
    <div class="flex items-center justify-between">
      <span class="text-xs uppercase tracking-wider text-[#a8a29e] font-semibold">Vault</span>
      <div class="flex items-center gap-2">
        <button
          class="text-xs text-sky-400 hover:text-sky-300 font-medium cursor-pointer"
          on:click={() => (showNewVaultModal = true)}
          title="Add Vault"
        >
          + Vault
        </button>
        <button
          class="text-xs text-emerald-400 hover:text-emerald-300 font-medium cursor-pointer"
          on:click={() => (showNewNoteModal = true)}
          title="New Note"
        >
          + Note
        </button>
      </div>
    </div>
    {#if notebooks.length > 0}
      <select
        class="bg-[#292524] text-sm text-[#f5f5f4] border border-[#383431] rounded px-2 py-1.5 focus:outline-none focus:border-emerald-500 cursor-pointer"
        value={activeNotebookId}
        on:change={(e) => onSelectNotebook(e.currentTarget.value)}
      >
        {#each notebooks as nb (nb.id)}
          <option value={nb.id}>{nb.name}</option>
        {/each}
      </select>
    {:else}
      <button
        class="w-full text-center py-2 px-3 bg-sky-950 border border-sky-800 text-sky-200 text-xs rounded hover:bg-sky-900 cursor-pointer"
        on:click={() => (showNewVaultModal = true)}
      >
        + Add / Create a Vault
      </button>
    {/if}
  </div>

  <!-- New Vault Input Box (when triggered) -->
  {#if showNewVaultModal}
    <div class="p-3 bg-[#292524] border-b border-[#383431] flex flex-col gap-2">
      <div class="text-xs font-semibold text-[#f5f5f4]">Add Notebook Vault</div>
      <input
        type="text"
        placeholder="Vault Name (e.g. Personal)"
        class="bg-[#1c1917] border border-[#383431] rounded px-2 py-1 text-xs text-[#f5f5f4] focus:outline-none focus:border-sky-500"
        bind:value={newVaultName}
      />
      <input
        type="text"
        placeholder="Directory Path (e.g. /data/notebooks/Personal)"
        class="bg-[#1c1917] border border-[#383431] rounded px-2 py-1 text-xs text-[#f5f5f4] focus:outline-none focus:border-sky-500"
        bind:value={newVaultPath}
        on:keydown={(e) => e.key === 'Enter' && handleAddVault()}
      />
      <div class="flex justify-end gap-2">
        <button
          class="text-xs text-[#a8a29e] hover:text-[#f5f5f4]"
          on:click={() => (showNewVaultModal = false)}
        >
          Cancel
        </button>
        <button
          class="text-xs bg-sky-600 hover:bg-sky-500 text-white px-2 py-0.5 rounded cursor-pointer"
          on:click={handleAddVault}
        >
          Add Vault
        </button>
      </div>
    </div>
  {/if}

  <!-- New Note Input Box (when triggered) -->
  {#if showNewNoteModal}
    <div class="p-3 bg-[#292524] border-b border-[#383431] flex flex-col gap-2">
      <input
        type="text"
        placeholder="Note name (e.g. Ideas.md)"
        class="bg-[#1c1917] border border-[#383431] rounded px-2 py-1 text-xs text-[#f5f5f4] focus:outline-none focus:border-emerald-500"
        bind:value={newNoteName}
        on:keydown={(e) => e.key === 'Enter' && handleCreateNote()}
      />
      <div class="flex justify-end gap-2">
        <button
          class="text-xs text-[#a8a29e] hover:text-[#f5f5f4]"
          on:click={() => (showNewNoteModal = false)}
        >
          Cancel
        </button>
        <button
          class="text-xs bg-emerald-600 hover:bg-emerald-500 text-white px-2 py-0.5 rounded"
          on:click={handleCreateNote}
        >
          Create
        </button>
      </div>
    </div>
  {/if}

  <!-- Accordion Sections Explorer -->
  <div class="flex-1 overflow-y-auto flex flex-col">
    <!-- Section: FILES -->
    <div class="border-b border-[#383431]/40">
      <button
        class="w-full bg-[#1c1917]/70 px-3 py-1.5 text-[11px] font-semibold text-[#a8a29e] uppercase tracking-wider flex items-center justify-between hover:bg-[#252220] transition-colors cursor-pointer select-none"
        on:click={() => (isFilesOpen = !isFilesOpen)}
      >
        <div class="flex items-center gap-1.5">
          <span class="text-[9px] text-[#78716c]">{isFilesOpen ? '▼' : '▶'}</span>
          <span>Files</span>
        </div>
      </button>

      {#if isFilesOpen}
        <div class="py-1">
          {#if fileTree.length === 0}
            <div class="px-4 py-4 text-center text-xs text-[#78716c]">
              Vault is empty.<br />Create a note to get started.
            </div>
          {:else}
            {#each fileTree as node (node.path)}
              {#if node.is_dir}
                <div class="px-3 py-1 text-xs font-semibold text-[#a8a29e] uppercase tracking-wider">
                  📁 {node.name}
                </div>
                {#if node.children}
                  {#each node.children as child (child.path)}
                    <button
                      class="w-full text-left pl-7 pr-3 py-1.5 text-xs truncate flex items-center gap-1.5 hover:bg-[#292524] cursor-pointer {activeNotePath === child.path && selectedTags.length === 0 ? 'bg-[#292524] text-emerald-400 font-medium' : 'text-[#d6d3d1]'}"
                      on:click={() => onSelectNote(child.path)}
                    >
                      📄 {child.name.replace(/\.md$/, '')}
                    </button>
                  {/each}
                {/if}
              {:else}
                <button
                  class="w-full text-left px-3 py-1.5 text-xs truncate flex items-center gap-1.5 hover:bg-[#292524] cursor-pointer {activeNotePath === node.path && selectedTags.length === 0 ? 'bg-[#292524] text-emerald-400 font-medium' : 'text-[#d6d3d1]'}"
                  on:click={() => onSelectNote(node.path)}
                >
                  📄 {node.name.replace(/\.md$/, '')}
                </button>
              {/if}
            {/each}
          {/if}
        </div>
      {/if}
    </div>

    <!-- Section: TAGS -->
    <div class="flex-1 flex flex-col min-h-0 border-b border-[#383431]/40">
      <div
        class="bg-[#1c1917]/70 px-3 py-1.5 text-[11px] font-semibold text-[#a8a29e] uppercase tracking-wider flex items-center justify-between hover:bg-[#252220] transition-colors cursor-pointer select-none"
        on:click={() => (isTagsOpen = !isTagsOpen)}
        role="button"
        tabindex="0"
        on:keydown={(e) => e.key === 'Enter' && (isTagsOpen = !isTagsOpen)}
      >
        <div class="flex items-center gap-1.5">
          <span class="text-[9px] text-[#78716c]">{isTagsOpen ? '▼' : '▶'}</span>
          <span>Tags</span>
          <span class="text-[10px] text-[#78716c] font-mono">({tags.length})</span>
        </div>
        {#if selectedTags.length > 0}
          <button
            class="text-[10px] text-emerald-400 hover:text-emerald-300 font-normal lowercase tracking-normal hover:underline cursor-pointer"
            on:click|stopPropagation={onClearTags}
            title="Clear active tag filters"
          >
            clear ({selectedTags.length})
          </button>
        {/if}
      </div>

      {#if isTagsOpen}
        <div class="py-1 overflow-y-auto flex-1">
          {#if tags.length === 0}
            <div class="px-4 py-4 text-center text-xs text-[#78716c]">
              No tags found in vault.
            </div>
          {:else}
            <div class="px-1 space-y-0.5">
              {#each tags as item (item.tag)}
                {@const isSelected = selectedTags.includes(item.tag)}
                <button
                  type="button"
                  class="w-full text-left px-2.5 py-1 text-xs rounded truncate flex items-center justify-between gap-1.5 hover:bg-[#292524] cursor-pointer transition-colors {isSelected ? 'bg-emerald-950/40 text-emerald-400 border border-emerald-800/40 font-medium' : 'text-[#d6d3d1]'}"
                  on:click={() => onToggleTag(item.tag)}
                >
                  <div class="flex items-center gap-2 truncate">
                    <input
                      type="checkbox"
                      checked={isSelected}
                      class="accent-emerald-500 rounded cursor-pointer pointer-events-none w-3.5 h-3.5"
                      tabindex="-1"
                      readonly
                    />
                    <span class="truncate font-mono">#{item.tag}</span>
                  </div>
                  <span class="text-[10px] text-[#78716c] font-mono bg-[#1c1917] px-1.5 py-0.2 rounded border border-[#383431]/60 flex-shrink-0">
                    {item.count}
                  </span>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </div>

  <!-- Footer Settings Button -->
  <div class="p-2 border-t border-[#383431] bg-[#1a1816]">
    <button
      class="flex items-center gap-2 text-xs text-[#a8a29e] hover:text-stone-100 transition-colors w-full px-2.5 py-1.5 rounded-md hover:bg-[#292524] cursor-pointer"
      on:click={onOpenSettings}
    >
      <span class="text-sm">⚙️</span>
      <span class="font-medium">Settings</span>
    </button>
  </div>
</aside>
