<script lang="ts">
  import type { GitStatusSummary } from '../types';

  export let gitStatus: GitStatusSummary | null = null;
  export let onCommit: (message: string) => Promise<void>;
  export let onOpenConflict: (file: string) => void;

  let commitMessage = '';
  let isSubmitting = false;
  let statusMessage = '';

  async function handleCommit() {
    const msg = commitMessage.trim() || 'Update notes';
    isSubmitting = true;
    statusMessage = 'Syncing...';
    try {
      await onCommit(msg);
      commitMessage = '';
      statusMessage = 'Synced';
      setTimeout(() => (statusMessage = ''), 3000);
    } catch (err: any) {
      statusMessage = err.message || 'Push failed';
    } finally {
      isSubmitting = false;
    }
  }
</script>

<div class="h-10 border-t border-[#383431] bg-[#1c1917] flex items-center justify-between px-3 sm:px-4 text-xs select-none shrink-0 z-10">
  <!-- Branch and Status Indicators -->
  <div class="flex items-center gap-2 sm:gap-3 min-w-0">
    <span class="flex items-center gap-1 font-mono text-[#a8a29e] shrink-0 font-medium">
      <span>🌿</span> {gitStatus?.branch || 'main'}
    </span>

    {#if gitStatus?.has_conflicts}
      <button
        class="bg-red-500/20 text-red-400 border border-red-500/40 px-2 py-0.5 rounded font-semibold cursor-pointer animate-pulse hover:bg-red-500/30 text-[11px] shrink-0"
        on:click={() => onOpenConflict(gitStatus.conflicted_files[0])}
      >
        ⚠️ Resolve {gitStatus.conflicted_files.length} Conflict(s)
      </button>
    {:else if gitStatus?.is_dirty}
      <span class="text-amber-400 flex items-center gap-1 font-mono text-[11px] shrink-0">
        <span class="w-1.5 h-1.5 rounded-full bg-amber-400"></span>
        {(gitStatus.modified?.length || 0) + (gitStatus.untracked?.length || 0)} dirty file(s)
      </span>
    {:else}
      <span class="text-emerald-400 flex items-center gap-1 font-mono text-[11px] shrink-0">
        <span class="w-1.5 h-1.5 rounded-full bg-emerald-400"></span>
        <span>Up to date</span>
      </span>
    {/if}

    {#if statusMessage}
      <span class="text-[#a8a29e] italic text-[11px] truncate">{statusMessage}</span>
    {/if}
  </div>

  <!-- Commit Controls -->
  {#if !gitStatus?.has_conflicts}
    <div class="flex items-center gap-1.5 sm:gap-2 shrink-0">
      <input
        type="text"
        placeholder="Commit msg..."
        class="bg-[#292524] border border-[#383431] rounded px-2 py-0.5 text-xs text-[#f5f5f4] placeholder-[#78716c] w-28 sm:w-44 focus:outline-none focus:border-emerald-500"
        bind:value={commitMessage}
        on:keydown={(e) => e.key === 'Enter' && handleCommit()}
      />
      <button
        class="bg-emerald-600 hover:bg-emerald-500 text-white font-medium px-2.5 py-0.5 rounded cursor-pointer transition-colors text-xs flex items-center space-x-1"
        on:click={handleCommit}
        disabled={isSubmitting}
      >
        <span>✓</span>
        <span class="hidden sm:inline">{isSubmitting ? 'Pushing...' : 'Commit & Push'}</span>
        <span class="sm:hidden">{isSubmitting ? '...' : 'Commit'}</span>
      </button>
    </div>
  {/if}
</div>
