<script lang="ts">
  import { lightboxStore, closeLightbox } from '../stores/lightbox';

  let scale = $state(1);
  let isDragging = $state(false);
  let startX = $state(0);
  let startY = $state(0);
  let translateX = $state(0);
  let translateY = $state(0);

  function resetView() {
    scale = 1;
    translateX = 0;
    translateY = 0;
  }

  function handleWheel(e: WheelEvent) {
    e.preventDefault();
    const delta = e.deltaY > 0 ? -0.1 : 0.1;
    scale = Math.min(Math.max(0.3, scale + delta), 5);
  }

  function handleMouseDown(e: MouseEvent) {
    if (e.button !== 0) return;
    isDragging = true;
    startX = e.clientX - translateX;
    startY = e.clientY - translateY;
  }

  function handleMouseMove(e: MouseEvent) {
    if (!isDragging) return;
    translateX = e.clientX - startX;
    translateY = e.clientY - startY;
  }

  function handleMouseUp() {
    isDragging = false;
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      closeLightbox();
    }
  }

  $effect(() => {
    if ($lightboxStore.isOpen) {
      resetView();
    }
  });
</script>

<svelte:window onkeydown={handleKeyDown} onmouseup={handleMouseUp} onmousemove={handleMouseMove} />

{#if $lightboxStore.isOpen}
  <div
    class="fixed inset-0 z-50 bg-black/85 backdrop-blur-sm flex flex-col items-center justify-between select-none"
    role="dialog"
    aria-modal="true"
  >
    <!-- Top Bar -->
    <header class="w-full flex items-center justify-between px-6 py-3 bg-[#18181b]/90 border-b border-[#27272a] text-stone-200">
      <div class="flex items-center space-x-3">
        <span class="font-medium text-sm">{$lightboxStore.title || 'Diagram Lightbox'}</span>
        <span class="text-xs text-stone-500 font-mono">({Math.round(scale * 100)}%)</span>
      </div>

      <div class="flex items-center space-x-2">
        <button
          type="button"
          class="px-2.5 py-1 text-xs bg-[#27272a] hover:bg-[#3f3f46] text-stone-300 rounded transition cursor-pointer"
          onclick={() => (scale = Math.min(scale + 0.2, 5))}
        >
          Zoom In (+)
        </button>
        <button
          type="button"
          class="px-2.5 py-1 text-xs bg-[#27272a] hover:bg-[#3f3f46] text-stone-300 rounded transition cursor-pointer"
          onclick={() => (scale = Math.max(scale - 0.2, 0.3))}
        >
          Zoom Out (-)
        </button>
        <button
          type="button"
          class="px-2.5 py-1 text-xs bg-[#27272a] hover:bg-[#3f3f46] text-stone-300 rounded transition cursor-pointer"
          onclick={resetView}
        >
          Reset
        </button>
        <button
          type="button"
          class="px-3 py-1 text-xs bg-red-900/60 hover:bg-red-800 text-red-200 rounded transition cursor-pointer ml-3 font-semibold"
          onclick={closeLightbox}
        >
          Close (Esc)
        </button>
      </div>
    </header>

    <!-- Canvas / Diagram Area -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="flex-1 w-full overflow-hidden flex items-center justify-center cursor-grab active:cursor-grabbing relative"
      onwheel={handleWheel}
      onmousedown={handleMouseDown}
    >
      <div
        class="transition-transform duration-75 origin-center max-w-full max-h-full flex items-center justify-center p-8 pointer-events-auto"
        style="transform: translate({translateX}px, {translateY}px) scale({scale});"
      >
        {#if $lightboxStore.type === 'svg'}
          {@html $lightboxStore.content}
        {:else if $lightboxStore.type === 'image'}
          <img src={$lightboxStore.content} alt="Diagram" class="max-w-none shadow-2xl rounded" />
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  :global(.cm-diagram-container) {
    max-width: 100%;
  }
</style>
