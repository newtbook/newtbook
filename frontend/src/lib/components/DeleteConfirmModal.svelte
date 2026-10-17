<script lang="ts">
  export let isOpen = false;
  export let noteTitle = '';
  export let notePath = '';
  export let onConfirm: () => Promise<void>;
  export let onClose: () => void;

  let isDeleting = false;
  let errorMsg = '';

  $: if (isOpen) {
    errorMsg = '';
  }

  async function handleDelete() {
    isDeleting = true;
    errorMsg = '';
    try {
      await onConfirm();
      onClose();
    } catch (err: any) {
      errorMsg = err.message || 'Failed to delete note.';
    } finally {
      isDeleting = false;
    }
  }
</script>

{#if isOpen}
  <div class="fixed inset-0 bg-black/75 flex items-center justify-center p-4 z-50 animate-fade-in">
    <div class="bg-[#201d1b] border border-rose-900/50 rounded-lg max-w-md w-full shadow-2xl overflow-hidden flex flex-col">
      <!-- Modal Header -->
      <div class="px-5 py-4 border-b border-[#383431] bg-rose-950/20 flex items-center justify-between">
        <h3 class="text-sm font-semibold text-rose-400 flex items-center gap-2">
          <span>🗑️</span> Delete Note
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
      <div class="p-5 space-y-3">
        {#if errorMsg}
          <div class="p-2.5 rounded bg-rose-950/40 border border-rose-900/60 text-xs text-rose-300">
            {errorMsg}
          </div>
        {/if}

        <p class="text-sm text-[#f5f5f4]">
          Are you sure you want to permanently delete <strong class="text-rose-300 font-semibold">{noteTitle || notePath}</strong>?
        </p>

        <div class="bg-[#171514] p-3 rounded border border-[#383431] text-xs font-mono text-[#a8a29e] break-all">
          File: {notePath}
        </div>

        <p class="text-xs text-[#78716c]">
          ⚠️ This action cannot be undone. Any wikilinks pointing to this file in other notes will become unresolved.
        </p>
      </div>

      <!-- Action Buttons -->
      <div class="px-5 py-3.5 bg-[#1c1917] border-t border-[#383431] flex items-center justify-end gap-2">
        <button
          type="button"
          class="px-3 py-1.5 rounded text-xs text-[#a8a29e] hover:text-[#f5f5f4] hover:bg-[#292524] transition-colors cursor-pointer"
          on:click={onClose}
          disabled={isDeleting}
        >
          Cancel
        </button>
        <button
          type="button"
          class="px-4 py-1.5 rounded text-xs font-medium bg-rose-600 hover:bg-rose-500 text-white transition-colors cursor-pointer disabled:opacity-50"
          on:click={handleDelete}
          disabled={isDeleting}
        >
          {isDeleting ? 'Deleting...' : 'Delete Note'}
        </button>
      </div>
    </div>
  </div>
{/if}
