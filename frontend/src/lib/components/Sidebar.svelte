<script lang="ts">
  import type { FileNode, ResolvedNotebook } from '../types';

  export let notebooks: ResolvedNotebook[] = [];
  export let activeNotebookId: string = '';
  export let fileTree: FileNode[] = [];
  export let activeNotePath: string = '';
  export let onSelectNotebook: (id: string) => void;
  export let onSelectNote: (path: string) => void;
  export let onCreateNote: (name: string) => void;
  export let onAddNotebook: (name: string, path: string) => void;
  export let onOpenSettings: () => void = () => {};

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

  <!-- File Tree Explorer -->
  <div class="flex-1 overflow-y-auto py-2">
    {#if fileTree.length === 0}
      <div class="px-4 py-8 text-center text-xs text-[#78716c]">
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
                class="w-full text-left pl-7 pr-3 py-1.5 text-xs truncate flex items-center gap-1.5 hover:bg-[#292524] cursor-pointer {activeNotePath === child.path ? 'bg-[#292524] text-emerald-400 font-medium' : 'text-[#d6d3d1]'}"
                on:click={() => onSelectNote(child.path)}
              >
                📄 {child.name.replace(/\.md$/, '')}
              </button>
            {/each}
          {/if}
        {:else}
          <button
            class="w-full text-left px-3 py-1.5 text-xs truncate flex items-center gap-1.5 hover:bg-[#292524] cursor-pointer {activeNotePath === node.path ? 'bg-[#292524] text-emerald-400 font-medium' : 'text-[#d6d3d1]'}"
            on:click={() => onSelectNote(node.path)}
          >
            📄 {node.name.replace(/\.md$/, '')}
          </button>
        {/if}
      {/each}
    {/if}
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
