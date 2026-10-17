<script lang="ts">
  export let isOpen = false;
  export let currentTitle = '';
  export let currentPath = '';
  export let onRename: (newTitle: string, newPath: string) => Promise<void>;
  export let onClose: () => void;

  let title = '';
  let path = '';
  let syncSlug = true;
  let isSubmitting = false;
  let errorMsg = '';

  $: if (isOpen) {
    title = currentTitle || '';
    path = currentPath || '';
    errorMsg = '';
    syncSlug = false;
  }

  function handleTitleInput(e: Event) {
    const target = e.target as HTMLInputElement;
    title = target.value;
    if (syncSlug) {
      const dir = currentPath.includes('/') ? currentPath.substring(0, currentPath.lastIndexOf('/') + 1) : '';
      const slug = title
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, '-')
        .replace(/(^-|-$)+/g, '');
      path = `${dir}${slug || 'untitled'}.md`;
    }
  }

  async function handleSubmit() {
    if (!path.trim()) {
      errorMsg = 'File path cannot be empty.';
      return;
    }
    let targetPath = path.trim();
    if (!targetPath.endsWith('.md')) {
      targetPath += '.md';
    }

    isSubmitting = true;
    errorMsg = '';
    try {
      await onRename(title.trim(), targetPath);
      onClose();
    } catch (err: any) {
      errorMsg = err.message || 'Failed to rename note.';
    } finally {
      isSubmitting = false;
    }
  }
</script>

{#if isOpen}
  <div class="fixed inset-0 bg-black/75 flex items-center justify-center p-4 z-50 animate-fade-in">
    <div class="bg-[#201d1b] border border-[#383431] rounded-lg max-w-md w-full shadow-2xl overflow-hidden flex flex-col">
      <!-- Modal Header -->
      <div class="px-5 py-4 border-b border-[#383431] bg-[#292524] flex items-center justify-between">
        <h3 class="text-sm font-semibold text-[#f5f5f4] flex items-center gap-2">
          <span>✏️</span> Rename Note
        </h3>
        <button
          type="button"
          class="text-xs text-[#a8a29e] hover:text-[#f5f5f4] transition-colors cursor-pointer"
          on:click={onClose}
        >
          ✕
        </button>
      </div>

      <!-- Modal Body -->
      <form on:submit|preventDefault={handleSubmit} class="p-5 space-y-4">
        {#if errorMsg}
          <div class="p-2.5 rounded bg-rose-950/40 border border-rose-900/60 text-xs text-rose-300">
            {errorMsg}
          </div>
        {/if}

        <div>
          <label for="rename-title" class="block text-xs font-medium text-[#a8a29e] mb-1.5">
            Display Title (Frontmatter)
          </label>
          <input
            id="rename-title"
            type="text"
            value={title}
            on:input={handleTitleInput}
            placeholder="e.g. My Important Project"
            class="w-full px-3 py-2 bg-[#171514] border border-[#383431] rounded text-sm text-[#f5f5f4] focus:outline-none focus:border-emerald-500 font-sans"
          />
        </div>

        <div>
          <div class="flex items-center justify-between mb-1.5">
            <label for="rename-slug" class="text-xs font-medium text-[#a8a29e]">
              File Name / Slug
            </label>
            <label class="flex items-center gap-1.5 text-[11px] text-[#78716c] cursor-pointer">
              <input
                type="checkbox"
                bind:checked={syncSlug}
                class="rounded bg-[#171514] border-[#383431] accent-emerald-500 cursor-pointer"
              />
              Sync to title
            </label>
          </div>
          <input
            id="rename-slug"
            type="text"
            bind:value={path}
            placeholder="e.g. Projects/my-important-project.md"
            class="w-full px-3 py-2 bg-[#171514] border border-[#383431] rounded text-sm text-[#f5f5f4] focus:outline-none focus:border-emerald-500 font-mono text-xs"
          />
        </div>

        <!-- Buttons -->
        <div class="pt-3 flex items-center justify-end gap-2 border-t border-[#383431]">
          <button
            type="button"
            class="px-3 py-1.5 rounded text-xs text-[#a8a29e] hover:text-[#f5f5f4] hover:bg-[#292524] transition-colors cursor-pointer"
            on:click={onClose}
            disabled={isSubmitting}
          >
            Cancel
          </button>
          <button
            type="submit"
            class="px-4 py-1.5 rounded text-xs font-medium bg-emerald-600 hover:bg-emerald-500 text-white transition-colors cursor-pointer disabled:opacity-50"
            disabled={isSubmitting}
          >
            {isSubmitting ? 'Renaming...' : 'Save Changes'}
          </button>
        </div>
      </form>
    </div>
  </div>
{/if}
