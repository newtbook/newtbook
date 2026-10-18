<script lang="ts">
  import type { TagNoteRef, TagSummary } from '../types';

  export let tags: TagSummary[] = [];
  export let selectedTags: string[] = [];
  export let onSelectNote: (path: string) => void;
  export let onRemoveTag: (tag: string) => void;
  export let onClearTags: () => void;

  $: matchingNotes = (() => {
    if (selectedTags.length === 0) return [];

    // Find the first selected tag's notes
    const firstSummary = tags.find((t) => t.tag === selectedTags[0]);
    if (!firstSummary) return [];

    // Filter to notes that contain ALL selected tags
    const filtered = firstSummary.notes.filter((note) => {
      return selectedTags.every((t) => note.tags.includes(t));
    });

    // Sort alphabetically by title
    return filtered.sort((a, b) => a.title.localeCompare(b.title));
  })();
</script>

<div class="flex-1 overflow-y-auto px-8 py-6 max-w-4xl w-full mx-auto select-none">
  <!-- Header Bar -->
  <div class="pb-6 border-b border-[#383431]">
    <div class="flex items-center justify-between gap-4 mb-2">
      <div class="flex items-center gap-3">
        <span class="text-2xl">🏷️</span>
        <div>
          <h1 class="text-xl font-bold text-[#f5f5f4]">Filtered Notes</h1>
          <p class="text-xs text-[#a8a29e]">
            Showing {matchingNotes.length} {matchingNotes.length === 1 ? 'note' : 'notes'} matching all {selectedTags.length} selected {selectedTags.length === 1 ? 'tag' : 'tags'} (AND filter)
          </p>
        </div>
      </div>
      {#if selectedTags.length > 0}
        <button
          type="button"
          class="text-xs text-[#a8a29e] hover:text-[#f5f5f4] bg-[#292524] hover:bg-[#383431] px-3 py-1.5 rounded border border-[#383431] transition-colors cursor-pointer"
          on:click={onClearTags}
        >
          Clear all filters
        </button>
      {/if}
    </div>

    <!-- Active Tag Chips -->
    <div class="flex flex-wrap items-center gap-2 mt-4">
      <span class="text-xs text-[#78716c] font-semibold uppercase tracking-wider mr-1">Active Tags:</span>
      {#each selectedTags as tag}
        <span class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded bg-emerald-950/60 border border-emerald-800 text-emerald-400 font-mono text-xs shadow-sm">
          <span>#{tag}</span>
          <button
            type="button"
            class="text-emerald-500 hover:text-emerald-200 ml-1 rounded-full p-0.5 hover:bg-emerald-900/60 transition-colors cursor-pointer text-xs leading-none"
            on:click={() => onRemoveTag(tag)}
            title="Remove #{tag} filter"
          >
            ✕
          </button>
        </span>
      {/each}
    </div>
  </div>

  <!-- Results List -->
  <div class="py-6">
    {#if matchingNotes.length === 0}
      <div class="py-16 text-center text-[#78716c] border border-dashed border-[#383431] rounded-lg">
        <div class="text-3xl mb-2">🔍</div>
        <div class="text-sm font-medium text-[#a8a29e]">No notes match all selected tags</div>
        <div class="text-xs mt-1">Try deselecting one or more tags to broaden your filter.</div>
      </div>
    {:else}
      <div class="grid grid-cols-1 gap-3">
        {#each matchingNotes as note (note.path)}
          <button
            type="button"
            class="w-full text-left p-4 rounded-lg bg-[#201d1b] border border-[#383431] hover:border-emerald-600/70 hover:bg-[#252220] transition-all cursor-pointer group flex flex-col gap-2"
            on:click={() => onSelectNote(note.path)}
          >
            <div class="flex items-center justify-between gap-4">
              <span class="font-semibold text-sm text-[#f5f5f4] group-hover:text-emerald-400 transition-colors">
                {note.title}
              </span>
              <span class="text-[11px] font-mono text-[#78716c] group-hover:text-[#a8a29e] transition-colors truncate max-w-xs">
                {note.path}
              </span>
            </div>

            <!-- Tags list for this note -->
            <div class="flex flex-wrap gap-1.5 mt-1">
              {#each note.tags as tag}
                {@const isMatched = selectedTags.includes(tag)}
                <span class="px-2 py-0.5 rounded text-[10px] font-mono border {isMatched ? 'bg-emerald-950/60 text-emerald-400 border-emerald-800/80 font-medium' : 'bg-[#1c1917] text-[#a8a29e] border-[#383431]'}">
                  #{tag}
                </span>
              {/each}
            </div>
          </button>
        {/each}
      </div>
    {/if}
  </div>
</div>
