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
    statusMessage = 'Pushing...';
    try {
      await onCommit(msg);
      commitMessage = '';
      statusMessage = 'Pushed to remote';
      setTimeout(() => (statusMessage = ''), 3000);
    } catch (err: any) {
      statusMessage = err.message || 'Push failed';
    } finally {
      isSubmitting = false;
    }
  }
</script>

{#if gitStatus && gitStatus.enabled}
  <div class="h-10 border-t border-[#383431] bg-[#201d1b] flex items-center justify-between px-4 text-xs select-none">
    <!-- Branch and Status Indicators -->
    <div class="flex items-center gap-3">
      <span class="flex items-center gap-1 font-mono text-[#a8a29e]">
        <span>🌿</span> {gitStatus.branch || 'main'}
      </span>

      {#if gitStatus.has_conflicts}
        <button
          class="bg-red-500/20 text-red-400 border border-red-500/40 px-2 py-0.5 rounded font-semibold cursor-pointer animate-pulse hover:bg-red-500/30"
          on:click={() => onOpenConflict(gitStatus.conflicted_files[0])}
        >
          ⚠️ Resolve {gitStatus.conflicted_files.length} Conflict(s)
        </button>
      {:else if gitStatus.is_dirty}
        <span class="text-amber-400 flex items-center gap-1">
          <span class="w-1.5 h-1.5 rounded-full bg-amber-400"></span>
          {gitStatus.modified.length + gitStatus.untracked.length} dirty file(s)
        </span>
      {:else}
        <span class="text-emerald-400 flex items-center gap-1">
          <span class="w-1.5 h-1.5 rounded-full bg-emerald-400"></span>
          Up to date
        </span>
      {/if}

      {#if statusMessage}
        <span class="text-[#a8a29e] italic">{statusMessage}</span>
      {/if}
    </div>

    <!-- Commit & Push Controls -->
    {#if !gitStatus.has_conflicts}
      <div class="flex items-center gap-2">
        <input
          type="text"
          placeholder="Commit message (optional)"
          class="bg-[#292524] border border-[#383431] rounded px-2.5 py-1 text-xs text-[#f5f5f4] placeholder-[#78716c] w-64 focus:outline-none focus:border-emerald-500"
          bind:value={commitMessage}
          on:keydown={(e) => e.key === 'Enter' && handleCommit()}
          disabled={isSubmitting || !gitStatus.is_dirty}
        />
        <button
          class="bg-emerald-600 hover:bg-emerald-500 disabled:bg-[#44403c] disabled:text-[#78716c] text-white font-medium px-3 py-1 rounded cursor-pointer disabled:cursor-not-allowed transition-colors"
          on:click={handleCommit}
          disabled={isSubmitting || !gitStatus.is_dirty}
        >
          {isSubmitting ? 'Pushing...' : 'Commit & Push'}
        </button>
      </div>
    {/if}
  </div>
{/if}
