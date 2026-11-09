<script lang="ts">
  import { excalidrawModalStore, closeExcalidrawModal } from '../stores/excalidrawModal';

  let currentJson = $state('');
  let parseError = $state('');

  $effect(() => {
    if ($excalidrawModalStore.isOpen) {
      currentJson = $excalidrawModalStore.code || '';
      parseError = '';
    }
  });

  function handleSave() {
    if (!$excalidrawModalStore.onSave) {
      closeExcalidrawModal();
      return;
    }

    try {
      if (currentJson.trim()) {
        JSON.parse(currentJson.trim());
      }
      $excalidrawModalStore.onSave(currentJson.trim());
      closeExcalidrawModal();
    } catch (e: any) {
      parseError = `Invalid JSON: ${e.message}`;
    }
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      closeExcalidrawModal();
    }
  }
</script>

<svelte:window onkeydown={handleKeyDown} />

{#if $excalidrawModalStore.isOpen}
  <div
    class="fixed inset-0 z-50 bg-black/85 backdrop-blur-sm flex flex-col items-center justify-center p-6"
    role="dialog"
    aria-modal="true"
  >
    <div class="w-full max-w-4xl bg-[#18181b] border border-[#27272a] rounded-lg shadow-2xl flex flex-col max-h-[90vh] overflow-hidden">
      <!-- Header -->
      <header class="flex items-center justify-between px-6 py-3 border-b border-[#27272a] bg-[#121214]">
        <div>
          <h2 class="text-sm font-semibold text-stone-200">Excalidraw Scene Editor</h2>
          <p class="text-xs text-stone-400">Edit or paste Excalidraw scene JSON. The live preview automatically renders your shapes.</p>
        </div>

        <div class="flex items-center space-x-2">
          <button
            type="button"
            class="px-3 py-1 text-xs bg-[#27272a] hover:bg-[#3f3f46] text-stone-300 rounded transition cursor-pointer"
            onclick={closeExcalidrawModal}
          >
            Cancel
          </button>
          <button
            type="button"
            class="px-4 py-1 text-xs bg-emerald-600 hover:bg-emerald-500 text-white font-medium rounded transition cursor-pointer"
            onclick={handleSave}
          >
            Save Scene
          </button>
        </div>
      </header>

      <!-- Body / Editor -->
      <div class="flex-1 p-4 flex flex-col space-y-2 overflow-hidden">
        {#if parseError}
          <div class="px-3 py-2 bg-red-950/50 border border-red-800 text-red-300 text-xs rounded font-mono">
            {parseError}
          </div>
        {/if}
        <textarea
          class="flex-1 w-full p-3 font-mono text-xs bg-[#09090b] border border-[#27272a] rounded text-stone-200 resize-none focus:outline-none focus:border-emerald-500"
          bind:value={currentJson}
          placeholder="Paste Excalidraw JSON with elements array..."
          spellcheck="false"
        ></textarea>
      </div>
    </div>
  </div>
{/if}
