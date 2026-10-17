<script lang="ts">
  import type { ConflictDetail } from '../types';

  export let conflict: ConflictDetail;
  export let onResolve: (mergedText: string) => Promise<void>;
  export let onCancel: () => void;

  let mergedContent = conflict.current;
  let isResolving = false;
  let errorMsg = '';

  function chooseOurs() {
    mergedContent = conflict.ours;
  }

  function chooseTheirs() {
    mergedContent = conflict.theirs;
  }

  async function handleSubmit() {
    isResolving = true;
    errorMsg = '';
    try {
      await onResolve(mergedContent);
    } catch (err: any) {
      errorMsg = err.message || 'Failed to resolve conflict';
    } finally {
      isResolving = false;
    }
  }
</script>

<div class="fixed inset-0 bg-black/80 flex items-center justify-center p-6 z-50">
  <div class="bg-[#201d1b] border border-[#383431] rounded-lg max-w-5xl w-full h-[85vh] flex flex-col shadow-2xl overflow-hidden">
    <!-- Header -->
    <div class="p-4 border-b border-[#383431] flex items-center justify-between bg-[#292524]">
      <div>
        <h2 class="text-sm font-bold text-amber-400 flex items-center gap-2">
          <span>⚠️</span> Merge Conflict: {conflict.path}
        </h2>
        <p class="text-xs text-[#a8a29e] mt-0.5">
          Choose between your local version or the remote version, or edit the merged result below.
        </p>
      </div>
      <button class="text-xs text-[#a8a29e] hover:text-[#f5f5f4]" on:click={onCancel}>
        Close
      </button>
    </div>

    <!-- 2-Pane Comparison: Ours vs. Theirs -->
    <div class="grid grid-cols-2 gap-px bg-[#383431] flex-1 min-h-0">
      <!-- Ours (Local) -->
      <div class="bg-[#1c1917] flex flex-col min-h-0">
        <div class="p-2 border-b border-[#383431] bg-[#24201e] flex items-center justify-between text-xs">
          <span class="font-semibold text-emerald-400">OURS (Your Local Changes)</span>
          <button
            class="text-[11px] bg-emerald-600/30 hover:bg-emerald-600/50 text-emerald-300 border border-emerald-600/50 px-2 py-0.5 rounded cursor-pointer"
            on:click={chooseOurs}
          >
            Use Entire Ours
          </button>
        </div>
        <pre class="flex-1 p-3 font-mono text-xs text-[#d6d3d1] whitespace-pre-wrap overflow-y-auto leading-relaxed">{conflict.ours || '(Empty)'}</pre>
      </div>

      <!-- Theirs (Remote) -->
      <div class="bg-[#1c1917] flex flex-col min-h-0">
        <div class="p-2 border-b border-[#383431] bg-[#24201e] flex items-center justify-between text-xs">
          <span class="font-semibold text-sky-400">THEIRS (Remote Incoming)</span>
          <button
            class="text-[11px] bg-sky-600/30 hover:bg-sky-600/50 text-sky-300 border border-sky-600/50 px-2 py-0.5 rounded cursor-pointer"
            on:click={chooseTheirs}
          >
            Use Entire Theirs
          </button>
        </div>
        <pre class="flex-1 p-3 font-mono text-xs text-[#d6d3d1] whitespace-pre-wrap overflow-y-auto leading-relaxed">{conflict.theirs || '(Empty)'}</pre>
      </div>
    </div>

    <!-- Merged Result Preview / Editor -->
    <div class="h-64 border-t border-[#383431] flex flex-col bg-[#1c1917]">
      <div class="p-2 bg-[#292524] border-b border-[#383431] flex items-center justify-between text-xs">
        <span class="font-semibold text-[#f5f5f4]">MERGED RESULT (Editable)</span>
        {#if errorMsg}
          <span class="text-red-400">{errorMsg}</span>
        {/if}
      </div>
      <textarea
        class="flex-1 p-3 font-mono text-xs bg-[#181514] text-[#f5f5f4] focus:outline-none resize-none leading-relaxed"
        bind:value={mergedContent}
      ></textarea>
    </div>

    <!-- Actions -->
    <div class="p-3 border-t border-[#383431] bg-[#201d1b] flex items-center justify-end gap-3">
      <button class="text-xs text-[#a8a29e] hover:text-[#f5f5f4]" on:click={onCancel}>
        Cancel
      </button>
      <button
        class="bg-emerald-600 hover:bg-emerald-500 disabled:bg-[#44403c] text-white font-medium text-xs px-4 py-1.5 rounded cursor-pointer transition-colors"
        on:click={handleSubmit}
        disabled={isResolving}
      >
        {isResolving ? 'Resolving...' : 'Mark Resolved & Auto-Push'}
      </button>
    </div>
  </div>
</div>
