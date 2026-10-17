<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import {
    pageActionsStore,
    executePageAction,
    type PageActionDefinition,
    type ReadPageActionContext,
    type ReadWritePageActionContext,
  } from '../plugins/registry';
  import RenameModal from './RenameModal.svelte';
  import DeleteConfirmModal from './DeleteConfirmModal.svelte';

  export let title: string = '';
  export let notePath: string = '';
  export let notebookId: string = '';
  export let isEditing: boolean = false;
  export let frontmatter: Record<string, any> = {};
  export let body: string = '';
  export let content: string = '';

  export let onRenameNote: (newTitle: string, newPath: string) => Promise<void>;
  export let onDeleteNote: () => Promise<void>;
  export let onUpdateFrontmatter: (
    patch: Record<string, any> | ((prev: Record<string, any>) => Record<string, any>)
  ) => Promise<void>;
  export let onUpdateBody: (newBody: string) => Promise<void>;
  export let onUpdateContent: (newContent: string) => Promise<void>;

  let isMenuOpen = false;
  let showRenameModal = false;
  let showDeleteModal = false;
  let menuContainer: HTMLDivElement | null = null;
  let toastMessage: string | null = null;
  let toastType: 'info' | 'error' | 'success' = 'info';
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  function showToast(message: string, type: 'info' | 'error' | 'success' = 'info') {
    toastMessage = message;
    toastType = type;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toastMessage = null;
    }, 4000);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape' && isMenuOpen) {
      isMenuOpen = false;
    }
  }

  function handleClickOutside(e: MouseEvent) {
    if (isMenuOpen && menuContainer && !menuContainer.contains(e.target as Node)) {
      isMenuOpen = false;
    }
  }

  onMount(() => {
    window.addEventListener('keydown', handleKeydown);
    window.addEventListener('click', handleClickOutside);
  });

  onDestroy(() => {
    window.removeEventListener('keydown', handleKeydown);
    window.removeEventListener('click', handleClickOutside);
    if (toastTimer) clearTimeout(toastTimer);
  });

  $: readContext = {
    notebookId,
    notePath,
    title,
    frontmatter: frontmatter || {},
    body,
    content,
  } as ReadPageActionContext;

  $: readWriteContext = {
    ...readContext,
    updateFrontmatter: onUpdateFrontmatter,
    updateBody: onUpdateBody,
    updateContent: onUpdateContent,
  } as ReadWritePageActionContext;

  // Filter actions based on isVisible
  $: visiblePluginActions = $pageActionsStore.filter((action) => {
    if (typeof action.isVisible === 'function') {
      try {
        return action.isVisible(readContext);
      } catch (e) {
        console.error(`[Plugin ${action.id}] isVisible error:`, e);
        return false;
      }
    }
    return true;
  });

  async function handlePluginActionClick(action: PageActionDefinition) {
    isMenuOpen = false;
    await executePageAction(action, readWriteContext, (msg, type) => showToast(msg, type));
  }
</script>

<div class="flex items-center justify-between mb-4 gap-4 min-h-[40px]">
  <div class="flex-1 min-w-0">
    {#if !isEditing && title}
      <h1 class="text-3xl font-extrabold tracking-tight text-[#fafaf9] truncate">
        {title}
      </h1>
    {/if}
  </div>

  <!-- Kebab Menu Trigger & Dropdown -->
  <div class="relative flex-shrink-0" bind:this={menuContainer}>
    <button
      type="button"
      class="w-8 h-8 rounded-md hover:bg-[#292524] text-[#a8a29e] hover:text-[#f5f5f4] flex items-center justify-center text-lg transition-colors cursor-pointer border border-transparent hover:border-[#383431]"
      on:click|stopPropagation={() => (isMenuOpen = !isMenuOpen)}
      title="Note options"
    >
      ⋮
    </button>

    {#if isMenuOpen}
      <div
        class="absolute right-0 top-full mt-1.5 w-60 bg-[#201d1b] border border-[#383431] rounded-lg shadow-2xl py-1 z-40 text-xs text-[#d6d3d1] divide-y divide-[#383431]/60 animate-fade-in"
      >
        <!-- Built-in Actions -->
        <div class="py-1">
          <button
            type="button"
            class="w-full text-left px-3 py-2 hover:bg-[#292524] hover:text-[#fafaf9] flex items-center gap-2 cursor-pointer transition-colors"
            on:click={() => {
              isMenuOpen = false;
              showRenameModal = true;
            }}
          >
            <span class="text-sm">✏️</span>
            <span>Rename note (title & slug)...</span>
          </button>
        </div>

        <!-- Plugin Actions (if any registered and visible) -->
        {#if visiblePluginActions.length > 0}
          <div class="py-1">
            {#each visiblePluginActions as action}
              <button
                type="button"
                class="w-full text-left px-3 py-2 hover:bg-[#292524] hover:text-[#fafaf9] flex items-center justify-between cursor-pointer transition-colors group"
                on:click={() => handlePluginActionClick(action)}
              >
                <span class="flex items-center gap-2 truncate">
                  {#if action.icon}
                    <span class="text-sm">{action.icon}</span>
                  {:else}
                    <span class="text-sm">⚡</span>
                  {/if}
                  <span class="truncate">{action.label}</span>
                </span>
                {#if action.access === 'readwrite'}
                  <span class="text-[9px] font-mono px-1 py-0.2 rounded bg-amber-950/60 text-amber-400 border border-amber-800/60 uppercase ml-2 flex-shrink-0">
                    rw
                  </span>
                {/if}
              </button>
            {/each}
          </div>
        {/if}

        <!-- Danger Actions -->
        <div class="py-1">
          <button
            type="button"
            class="w-full text-left px-3 py-2 hover:bg-rose-950/40 text-rose-400 hover:text-rose-300 flex items-center gap-2 cursor-pointer transition-colors"
            on:click={() => {
              isMenuOpen = false;
              showDeleteModal = true;
            }}
          >
            <span class="text-sm">🗑️</span>
            <span>Delete note...</span>
          </button>
        </div>
      </div>
    {/if}
  </div>
</div>

<!-- Toast notification banner -->
{#if toastMessage}
  <div
    class="fixed bottom-6 right-6 z-50 px-4 py-2.5 rounded-lg shadow-2xl text-xs flex items-center gap-2.5 border animate-fade-in {toastType === 'error' ? 'bg-rose-950 text-rose-200 border-rose-800' : toastType === 'success' ? 'bg-emerald-950 text-emerald-200 border-emerald-800' : 'bg-[#201d1b] text-[#f5f5f4] border-[#383431]'}"
  >
    <span>{toastType === 'error' ? '⚠️' : toastType === 'success' ? '✅' : 'ℹ️'}</span>
    <span>{toastMessage}</span>
  </div>
{/if}

<!-- Modals -->
<RenameModal
  isOpen={showRenameModal}
  currentTitle={title}
  currentPath={notePath}
  onRename={onRenameNote}
  onClose={() => (showRenameModal = false)}
/>

<DeleteConfirmModal
  isOpen={showDeleteModal}
  noteTitle={title}
  notePath={notePath}
  onConfirm={onDeleteNote}
  onClose={() => (showDeleteModal = false)}
/>
