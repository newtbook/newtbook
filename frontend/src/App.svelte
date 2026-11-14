<script lang="ts">
  import { onMount } from 'svelte';
  import type { ConflictDetail, FileNode, GitStatusSummary, NoteDetail, ResolvedNotebook, TagSummary } from './lib/types';
  import {
    fetchNotebooks,
    addNotebook,
    fetchVaultTree,
    fetchTags,
    fetchNote,
    saveNote,
    deleteNote,
    renameNote,
    fetchGitStatus,
    commitAndPush,
    fetchGitConflict,
    resolveGitConflict,
  } from './lib/api';
  import Sidebar from './lib/components/Sidebar.svelte';
  import Editor from './lib/components/Editor.svelte';
  import FrontmatterPanel from './lib/components/FrontmatterPanel.svelte';
  import NoteHeader from './lib/components/NoteHeader.svelte';
  import TagResultsView from './lib/components/TagResultsView.svelte';
  import GitBar from './lib/components/GitBar.svelte';
  import ConflictModal from './lib/components/ConflictModal.svelte';
  import SettingsModal from './lib/components/SettingsModal.svelte';
  import DiagramLightboxModal from './lib/components/DiagramLightboxModal.svelte';
  import ExcalidrawModal from './lib/components/ExcalidrawModal.svelte';
  import { pluginRegistry } from './lib/plugins/registry';
  import { refreshSettings, notifySettingChange } from './lib/stores/settings';
  import { load as parseYaml, dump as dumpYaml } from 'js-yaml';

  let notebooks: ResolvedNotebook[] = [];
  let activeNotebook: ResolvedNotebook | null = null;
  let fileTree: FileNode[] = [];
  let tags: TagSummary[] = [];
  let selectedTags: string[] = [];
  let activeNotePath = '';
  let activeNote: NoteDetail | null = null;
  let activeFrontmatter: string | undefined = undefined;
  let activeBody = '';
  let isSidebarOpen = true;
  let saveStatus = 'Ready';
  let saveTimeout: ReturnType<typeof setTimeout> | null = null;

  let gitStatus: GitStatusSummary | null = null;
  let activeConflict: ConflictDetail | null = null;
  let showSettingsModal = false;
  let isFrontmatterEditing = false;

  let parsedFrontmatter: Record<string, any> = {};
  $: {
    if (activeFrontmatter && activeFrontmatter.trim().length > 0) {
      try {
        const obj = parseYaml(activeFrontmatter);
        if (obj && typeof obj === 'object' && !Array.isArray(obj)) {
          parsedFrontmatter = obj as Record<string, any>;
        } else {
          parsedFrontmatter = {};
        }
      } catch {
        parsedFrontmatter = {};
      }
    } else {
      parsedFrontmatter = {};
    }
  }

  $: displayTitle = parsedFrontmatter?.title
    ? String(parsedFrontmatter.title)
    : (activeNotePath.split('/').pop()?.replace(/\.md$/, '') || 'Untitled');

  function buildUrl(vaultId?: string, notePath?: string, activeTags?: string[]): string {
    const vId = vaultId || activeNotebook?.id;
    if (!vId) return '/';

    if (activeTags && activeTags.length > 0) {
      const encodedTags = encodeURIComponent(activeTags.join(','));
      return `/vault/${encodeURIComponent(vId)}?tags=${encodedTags}`;
    }

    if (notePath) {
      return `/vault/${encodeURIComponent(vId)}/notes/${encodeURI(notePath)}`;
    }

    return `/vault/${encodeURIComponent(vId)}`;
  }

  function pushStateUrl(opts: { notePath?: string; tags?: string[] }) {
    if (!activeNotebook) return;
    const url = buildUrl(activeNotebook.id, opts.notePath, opts.tags);
    if (window.location.pathname + window.location.search !== url) {
      window.history.pushState(
        { notebookId: activeNotebook.id, notePath: opts.notePath, tags: opts.tags },
        '',
        url
      );
    }
  }

  function replaceStateUrl(opts: { notePath?: string; tags?: string[] }) {
    if (!activeNotebook) return;
    const url = buildUrl(activeNotebook.id, opts.notePath, opts.tags);
    window.history.replaceState(
      { notebookId: activeNotebook.id, notePath: opts.notePath, tags: opts.tags },
      '',
      url
    );
  }

  function parseRoute(): { vaultId?: string; notePath?: string; tags?: string[] } {
    const pathname = window.location.pathname;
    const searchParams = new URLSearchParams(window.location.search);

    const tagsParam = searchParams.get('tags');
    const tags = tagsParam
      ? tagsParam
          .split(',')
          .map((t) => decodeURIComponent(t.trim()))
          .filter(Boolean)
      : undefined;

    // Pattern: /vault/:vaultId/notes/:notePath
    const noteMatch = pathname.match(/^\/vault\/([^/]+)\/notes\/(.+)$/);
    if (noteMatch) {
      const vaultId = decodeURIComponent(noteMatch[1]);
      const notePath = decodeURI(noteMatch[2]);
      return { vaultId, notePath, tags };
    }

    // Pattern: /vault/:vaultId
    const vaultMatch = pathname.match(/^\/vault\/([^/]+)/);
    if (vaultMatch) {
      const vaultId = decodeURIComponent(vaultMatch[1]);
      return { vaultId, tags };
    }

    return { tags };
  }

  async function handleRouteFromLocation(isInitial = false) {
    const route = parseRoute();
    const targetVaultId = route.vaultId || notebooks[0]?.id;
    if (!targetVaultId) return;

    if (!activeNotebook || activeNotebook.id !== targetVaultId) {
      await selectNotebook(targetVaultId, route.notePath, route.tags, !isInitial);
    } else {
      if (route.tags && route.tags.length > 0) {
        selectedTags = route.tags;
      } else {
        selectedTags = [];
        if (route.notePath && route.notePath !== activeNotePath) {
          await selectNote(route.notePath, !isInitial);
        }
      }
    }
  }

  async function refreshTags() {
    if (activeNotebook) {
      try {
        tags = await fetchTags(activeNotebook.id);
      } catch (e) {
        console.error('Failed to fetch tags:', e);
        tags = [];
      }
    } else {
      tags = [];
    }
  }

  function handleToggleTag(tag: string) {
    if (selectedTags.includes(tag)) {
      selectedTags = selectedTags.filter((t) => t !== tag);
    } else {
      selectedTags = [...selectedTags, tag];
    }
    if (selectedTags.length > 0) {
      pushStateUrl({ tags: selectedTags });
    } else if (activeNotePath) {
      pushStateUrl({ notePath: activeNotePath });
    } else {
      pushStateUrl({});
    }
  }

  function handleRemoveTag(tag: string) {
    handleToggleTag(tag);
  }

  function handleClearTags() {
    selectedTags = [];
    if (activeNotePath) {
      pushStateUrl({ notePath: activeNotePath });
    } else {
      pushStateUrl({});
    }
  }

  onMount(async () => {
    try {
      if (typeof window !== 'undefined' && window.innerWidth < 768) {
        isSidebarOpen = false;
      }
      notebooks = await fetchNotebooks();
      if (notebooks.length > 0) {
        await handleRouteFromLocation(true);
      } else {
        await refreshSettings();
      }
      setupWebSocket();
      pluginRegistry.loadInstalledPlugins();

      window.addEventListener('popstate', async () => {
        await handleRouteFromLocation(false);
      });
    } catch (err) {
      console.error('Initialization error:', err);
    }
  });

  function setupWebSocket() {
    const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const wsUrl = `${protocol}//${window.location.host}/ws`;
    const socket = new WebSocket(wsUrl);

    socket.onmessage = async (event) => {
      try {
        const change = JSON.parse(event.data);

        // Handle live setting changed
        if (change.kind === 'setting_changed') {
          if (change.namespace && change.key) {
            notifySettingChange(change.namespace, change.key, change.evaluated_value);
          }
          if (activeNotebook) {
            await refreshSettings(activeNotebook.id);
          }
          return;
        }

        if (activeNotebook && change.notebook_id === activeNotebook.id) {
          // Refresh tree and tags
          fileTree = await fetchVaultTree(activeNotebook.id);
          await refreshTags();
          await refreshGitStatus();

          // If current note was updated remotely
          if (change.path === activeNotePath && change.kind === 'modify') {
            const updated = await fetchNote(activeNotebook.id, activeNotePath);
            const currentAssembled = assembleNoteContent(activeFrontmatter, activeBody);
            if (updated.content !== currentAssembled) {
              activeNote = updated;
              activeFrontmatter = updated.frontmatter_yaml ?? undefined;
              activeBody = updated.body ?? '';
            }
          }
        }
      } catch (e) {
        console.error('WebSocket parse error:', e);
      }
    };
  }

  async function refreshGitStatus() {
    if (activeNotebook) {
      try {
        gitStatus = await fetchGitStatus(activeNotebook.id);
      } catch (e) {
        gitStatus = null;
      }
    } else {
      gitStatus = null;
    }
  }

  async function selectNotebook(
    id: string,
    initialNotePath?: string,
    initialTags?: string[],
    shouldPushState = true
  ) {
    activeNotebook = notebooks.find((n) => n.id === id) || null;
    if (!activeNotebook) return;
    await refreshSettings(id);
    fileTree = await fetchVaultTree(id);
    await refreshTags();
    await refreshGitStatus();

    // Open tag view or initial note or default note
    if (initialTags && initialTags.length > 0) {
      selectedTags = initialTags;
      if (shouldPushState) {
        pushStateUrl({ tags: selectedTags });
      } else {
        replaceStateUrl({ tags: selectedTags });
      }
    } else if (initialNotePath) {
      selectedTags = [];
      await selectNote(initialNotePath, shouldPushState);
    } else if (activeNotebook.default_note) {
      selectedTags = [];
      await selectNote(activeNotebook.default_note, shouldPushState);
    } else if (fileTree.length > 0) {
      selectedTags = [];
      const first = findFirstFile(fileTree);
      if (first) await selectNote(first, shouldPushState);
    } else {
      selectedTags = [];
      activeNote = null;
      activeNotePath = '';
      activeFrontmatter = undefined;
      activeBody = '';
      if (shouldPushState) {
        pushStateUrl({});
      } else {
        replaceStateUrl({});
      }
    }
  }

  function findFirstFile(nodes: FileNode[]): string | null {
    for (const node of nodes) {
      if (!node.is_dir) return node.path;
      if (node.children) {
        const found = findFirstFile(node.children);
        if (found) return found;
      }
    }
    return null;
  }

  async function selectNote(path: string, shouldPushState = true) {
    if (!activeNotebook) return;
    try {
      activeNotePath = path;
      activeNote = await fetchNote(activeNotebook.id, path);
      activeFrontmatter = activeNote.frontmatter_yaml ?? undefined;
      activeBody = activeNote.body ?? '';
      saveStatus = 'Saved';
      if (shouldPushState) {
        pushStateUrl({ notePath: path });
      } else {
        replaceStateUrl({ notePath: path });
      }
    } catch (err) {
      console.error('Failed to load note:', err);
    }
  }

  function assembleNoteContent(frontmatter: string | undefined, body: string): string {
    const trimmedFm = frontmatter?.trim();
    if (trimmedFm && trimmedFm.length > 0) {
      let cleanFm = trimmedFm.replace(/^---\r?\n/, '').replace(/\r?\n---$/, '').trim();

      // Automatically maintain created and updated dates in frontmatter
      const now = new Date().toISOString().replace('T', ' ').slice(0, 16);
      const dateOnly = now.slice(0, 10);

      // Preserve existing created date if present, or set it automatically
      const createdMatch = cleanFm.match(/^created:\s*(.*)$/m);
      if (!createdMatch) {
        cleanFm = `${cleanFm}\ncreated: ${activeNote?.created_at || dateOnly}`;
      }

      // Always update 'updated' date automatically on save
      if (cleanFm.match(/^updated:\s*.*/m)) {
        cleanFm = cleanFm.replace(/^updated:\s*.*/m, `updated: ${now}`);
      } else {
        cleanFm = `${cleanFm}\nupdated: ${now}`;
      }

      return `---\n${cleanFm.trim()}\n---\n\n${body}`;
    }
    return body;
  }

  function triggerSave() {
    saveStatus = 'Unsaved changes...';

    if (saveTimeout) clearTimeout(saveTimeout);
    saveTimeout = setTimeout(async () => {
      if (activeNotebook && activeNotePath) {
        try {
          saveStatus = 'Saving...';
          const fullContent = assembleNoteContent(activeFrontmatter, activeBody);
          await saveNote(activeNotebook.id, activeNotePath, fullContent);
          saveStatus = 'Saved';
          await refreshGitStatus();
        } catch (err) {
          saveStatus = 'Error saving';
          console.error(err);
        }
      }
    }, 500);
  }

  function handleBodyChange(newBody: string) {
    activeBody = newBody;
    triggerSave();
  }

  function handleFrontmatterChange(newFrontmatter: string) {
    activeFrontmatter = newFrontmatter;
    triggerSave();
  }

  async function handleRenameNote(newTitle: string, newPath: string) {
    if (!activeNotebook || !activeNotePath) return;
    const oldPath = activeNotePath;

    if (newTitle && newTitle !== parsedFrontmatter.title) {
      if (activeFrontmatter && activeFrontmatter.trim().length > 0) {
        if (activeFrontmatter.match(/^title:\s*.*/m)) {
          activeFrontmatter = activeFrontmatter.replace(/^title:\s*.*/m, `title: ${newTitle}`);
        } else {
          activeFrontmatter = `title: ${newTitle}\n${activeFrontmatter}`;
        }
      } else {
        activeFrontmatter = `title: ${newTitle}\n`;
      }
    }

    if (newPath !== oldPath) {
      await renameNote(activeNotebook.id, oldPath, newPath);
      activeNotePath = newPath;
    }

    const fullContent = assembleNoteContent(activeFrontmatter, activeBody);
    await saveNote(activeNotebook.id, activeNotePath, fullContent);
    fileTree = await fetchVaultTree(activeNotebook.id);
    await selectNote(activeNotePath);
    await refreshGitStatus();
  }

  async function handleDeleteNote() {
    if (!activeNotebook || !activeNotePath) return;
    const pathToDelete = activeNotePath;
    await deleteNote(activeNotebook.id, pathToDelete);
    fileTree = await fetchVaultTree(activeNotebook.id);
    await refreshGitStatus();

    const first = findFirstFile(fileTree);
    if (first) {
      await selectNote(first);
    } else {
      activeNote = null;
      activeNotePath = '';
      activeFrontmatter = undefined;
      activeBody = '';
    }
  }

  async function handleUpdateFrontmatterFromPlugin(
    patch: Record<string, any> | ((prev: Record<string, any>) => Record<string, any>)
  ) {
    const newProps = typeof patch === 'function' ? patch(parsedFrontmatter) : { ...parsedFrontmatter, ...patch };
    activeFrontmatter = dumpYaml(newProps);
    triggerSave();
  }

  async function handleUpdateBodyFromPlugin(newBody: string) {
    activeBody = newBody;
    triggerSave();
  }

  async function handleUpdateContentFromPlugin(newContent: string) {
    const trimmed = newContent.trimStart();
    if (trimmed.startsWith('---')) {
      const afterStart = trimmed.slice(3);
      const endIdx = afterStart.indexOf('\n---');
      if (endIdx !== -1) {
        activeFrontmatter = afterStart.slice(0, endIdx).trim();
        activeBody = afterStart.slice(endIdx + 4).trimStart();
        triggerSave();
        return;
      }
    }
    activeFrontmatter = undefined;
    activeBody = newContent;
    triggerSave();
  }

  async function handleCreateNote(name: string) {
    if (!activeNotebook) return;
    const initialText = `# ${name.replace(/\.md$/, '')}\n\n`;
    await saveNote(activeNotebook.id, name, initialText);
    fileTree = await fetchVaultTree(activeNotebook.id);
    await refreshGitStatus();
    await selectNote(name);
  }

  function handleWikilinkNavigation(target: string) {
    let notePath = target;
    if (!notePath.endsWith('.md')) notePath += '.md';

    const exists = checkFileExists(fileTree, notePath);
    if (exists) {
      selectNote(notePath);
    } else {
      if (confirm(`Note "${notePath}" does not exist. Create it now?`)) {
        handleCreateNote(notePath);
      }
    }
  }

  function checkFileExists(nodes: FileNode[], target: string): boolean {
    for (const node of nodes) {
      if (!node.is_dir && (node.path === target || node.name === target)) return true;
      if (node.children && checkFileExists(node.children, target)) return true;
    }
    return false;
  }

  async function handleGitCommit(message: string) {
    if (!activeNotebook) return;
    await commitAndPush(activeNotebook.id, message);
    await refreshGitStatus();
  }

  async function handleOpenConflict(file: string) {
    if (!activeNotebook) return;
    try {
      activeConflict = await fetchGitConflict(activeNotebook.id, file);
    } catch (err) {
      console.error('Failed to load conflict:', err);
    }
  }

  async function handleResolveConflict(mergedText: string) {
    if (!activeNotebook || !activeConflict) return;
    await resolveGitConflict(activeNotebook.id, activeConflict.path, mergedText);
    activeConflict = null;
    await refreshGitStatus();
    if (activeNotePath) {
      await selectNote(activeNotePath);
    }
  }

  async function handleAddNotebook(name: string, path: string) {
    try {
      const created = await addNotebook(name, path);
      notebooks = [...notebooks, created];
      await selectNotebook(created.id);
    } catch (err: any) {
      alert(`Failed to add vault: ${err.message}`);
    }
  }
</script>

<div class="h-screen w-screen flex flex-col bg-[#1c1917] text-[#f5f5f4] overflow-hidden">
  <!-- Top App Bar -->
  <header class="h-11 border-b border-[#383431] flex items-center px-3 sm:px-4 justify-between bg-[#201d1b] select-none">
    <div class="flex items-center gap-2 sm:gap-3 min-w-0">
      <!-- Mobile Sidebar Toggle -->
      <button
        type="button"
        class="p-1 rounded text-[#a8a29e] hover:text-white hover:bg-[#2c2826] transition-colors cursor-pointer md:hidden shrink-0"
        onclick={() => (isSidebarOpen = !isSidebarOpen)}
        title="Toggle Sidebar"
        aria-label="Toggle Sidebar"
      >
        <svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16" />
        </svg>
      </button>

      <img src="/logo.svg" alt="Newtbook" class="logo-icon w-6 h-6 object-contain shrink-0" style="width: 24px; height: 24px; max-width: 24px; max-height: 24px;" />
      <span class="font-bold text-xs tracking-wider uppercase text-emerald-400 shrink-0">Newtbook</span>
      <span class="text-xs text-[#78716c] shrink-0">/</span>
      <span class="text-xs text-[#d6d3d1] font-medium truncate">{activeNotebook ? activeNotebook.name : 'No Vault Selected'}</span>
      {#if selectedTags.length > 0}
        <span class="text-xs text-[#78716c] shrink-0">/</span>
        <span class="text-xs text-emerald-400 font-mono truncate">tags ({selectedTags.map(t => '#' + t).join(', ')})</span>
      {:else if activeNotePath}
        <span class="text-xs text-[#78716c] shrink-0">/</span>
        <span class="text-xs text-[#f5f5f4] truncate">{activeNotePath}</span>
      {/if}
    </div>
    <div class="flex items-center gap-4 text-xs text-[#a8a29e] shrink-0">
      <span>{saveStatus}</span>
    </div>
  </header>

  <!-- Workspace Body -->
  <div class="flex-1 flex overflow-hidden relative">
    <!-- Mobile Backdrop -->
    {#if isSidebarOpen}
      <button
        type="button"
        class="fixed inset-0 top-11 bg-black/60 z-30 md:hidden cursor-pointer"
        onclick={() => (isSidebarOpen = false)}
        aria-label="Close sidebar"
      ></button>
    {/if}

    <!-- Sidebar (Drawer on Mobile, Docked on Desktop) -->
    <div class="{isSidebarOpen ? 'translate-x-0' : '-translate-x-full md:translate-x-0'} fixed inset-y-0 left-0 top-11 z-40 md:static md:top-auto md:z-auto transition-transform duration-200 ease-in-out h-[calc(100%-44px)] md:h-full shrink-0 shadow-2xl md:shadow-none">
      <Sidebar
        {notebooks}
        activeNotebookId={activeNotebook ? activeNotebook.id : ''}
        {fileTree}
        {activeNotePath}
        {tags}
        {selectedTags}
        onSelectNotebook={selectNotebook}
        onSelectNote={(path) => {
          selectedTags = [];
          selectNote(path);
          if (typeof window !== 'undefined' && window.innerWidth < 768) {
            isSidebarOpen = false;
          }
        }}
        onCreateNote={handleCreateNote}
        onAddNotebook={handleAddNotebook}
        onToggleTag={handleToggleTag}
        onClearTags={handleClearTags}
        onOpenSettings={() => (showSettingsModal = true)}
      />
    </div>

    <!-- Main Note View & Editor -->
    <main class="flex-1 flex flex-col overflow-hidden bg-[#1c1917] w-full min-w-0">
      {#if selectedTags.length > 0}
        <TagResultsView
          {tags}
          {selectedTags}
          onSelectNote={(path) => {
            selectedTags = [];
            selectNote(path);
          }}
          onRemoveTag={handleRemoveTag}
          onClearTags={handleClearTags}
        />
      {:else if activeNote}
        <div class="flex-1 overflow-y-auto px-4 sm:px-8 py-4 sm:py-6 max-w-4xl w-full mx-auto">
          <!-- Note Header with Kebab Menu & Page Actions -->
          <NoteHeader
            title={displayTitle}
            notePath={activeNotePath}
            notebookId={activeNotebook ? activeNotebook.id : ''}
            isEditing={isFrontmatterEditing}
            frontmatter={parsedFrontmatter}
            body={activeBody}
            content={assembleNoteContent(activeFrontmatter, activeBody)}
            onRenameNote={handleRenameNote}
            onDeleteNote={handleDeleteNote}
            onUpdateFrontmatter={handleUpdateFrontmatterFromPlugin}
            onUpdateBody={handleUpdateBodyFromPlugin}
            onUpdateContent={handleUpdateContentFromPlugin}
          />

          <!-- Frontmatter Panel -->
          <FrontmatterPanel
            rawFrontmatter={activeFrontmatter}
            bind:isEditing={isFrontmatterEditing}
            noteTitle={activeNotePath.split('/').pop()?.replace(/\.md$/, '') || 'Untitled'}
            createdAt={activeNote.created_at}
            updatedAt={activeNote.updated_at}
            onChange={handleFrontmatterChange}
            onAddFrontmatter={() => {
              const title = activeNotePath.split('/').pop()?.replace(/\.md$/, '') || 'Untitled';
              activeFrontmatter = `title: ${title}\n`;
              triggerSave();
            }}
          />

          <!-- Live Preview Editor -->
          <div class="min-h-[500px]">
            <Editor
              content={activeBody}
              onChange={handleBodyChange}
              onNavigate={handleWikilinkNavigation}
            />
          </div>
        </div>
      {:else}
        <div class="flex-1 flex items-center justify-center text-xs text-[#78716c]">
          Select or create a note in the sidebar to begin.
        </div>
      {/if}

      <!-- Bottom Git Sync Bar -->
      <GitBar
        {gitStatus}
        onCommit={handleGitCommit}
        onOpenConflict={handleOpenConflict}
      />
    </main>
  </div>

  <!-- Conflict Resolution Modal -->
  {#if activeConflict}
    <ConflictModal
      conflict={activeConflict}
      onResolve={handleResolveConflict}
      onCancel={() => (activeConflict = null)}
    />
  {/if}

  <!-- Settings Modal -->
  <SettingsModal
    isOpen={showSettingsModal}
    {activeNotebook}
    onClose={() => (showSettingsModal = false)}
  />

  <!-- Diagram Lightbox Modal -->
  <DiagramLightboxModal />

  <!-- Excalidraw Whiteboard Modal -->
  <ExcalidrawModal />
</div>
