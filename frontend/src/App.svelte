<script lang="ts">
  import { onMount } from 'svelte';
  import type { ConflictDetail, FileNode, GitStatusSummary, NoteDetail, ResolvedNotebook } from './lib/types';
  import {
    fetchNotebooks,
    addNotebook,
    fetchVaultTree,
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
  import GitBar from './lib/components/GitBar.svelte';
  import ConflictModal from './lib/components/ConflictModal.svelte';
  import SettingsModal from './lib/components/SettingsModal.svelte';
  import { pluginRegistry } from './lib/plugins/registry';
  import { refreshSettings, notifySettingChange } from './lib/stores/settings';
  import { load as parseYaml, dump as dumpYaml } from 'js-yaml';

  let notebooks: ResolvedNotebook[] = [];
  let activeNotebook: ResolvedNotebook | null = null;
  let fileTree: FileNode[] = [];
  let activeNotePath = '';
  let activeNote: NoteDetail | null = null;
  let activeFrontmatter: string | undefined = undefined;
  let activeBody = '';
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

  onMount(async () => {
    try {
      notebooks = await fetchNotebooks();
      if (notebooks.length > 0) {
        await selectNotebook(notebooks[0].id);
      } else {
        await refreshSettings();
      }
      setupWebSocket();
      pluginRegistry.loadInstalledPlugins();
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
          // Refresh tree
          fileTree = await fetchVaultTree(activeNotebook.id);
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

  async function selectNotebook(id: string) {
    activeNotebook = notebooks.find((n) => n.id === id) || null;
    if (!activeNotebook) return;
    await refreshSettings(id);
    fileTree = await fetchVaultTree(id);
    await refreshGitStatus();

    // Open default note or first file if available
    if (activeNotebook.default_note) {
      await selectNote(activeNotebook.default_note);
    } else if (fileTree.length > 0) {
      const first = findFirstFile(fileTree);
      if (first) await selectNote(first);
    } else {
      activeNote = null;
      activeNotePath = '';
      activeFrontmatter = undefined;
      activeBody = '';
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

  async function selectNote(path: string) {
    if (!activeNotebook) return;
    try {
      activeNotePath = path;
      activeNote = await fetchNote(activeNotebook.id, path);
      activeFrontmatter = activeNote.frontmatter_yaml ?? undefined;
      activeBody = activeNote.body ?? '';
      saveStatus = 'Saved';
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
  <header class="h-11 border-b border-[#383431] flex items-center px-4 justify-between bg-[#201d1b] select-none">
    <div class="flex items-center gap-3">
      <img src="/logo.svg" alt="Newtbook" class="logo-icon w-6 h-6 object-contain" style="width: 24px; height: 24px; max-width: 24px; max-height: 24px;" />
      <span class="font-bold text-xs tracking-wider uppercase text-emerald-400">Newtbook</span>
      <span class="text-xs text-[#78716c]">/</span>
      <span class="text-xs text-[#d6d3d1] font-medium">{activeNotebook ? activeNotebook.name : 'No Vault Selected'}</span>
      {#if activeNotePath}
        <span class="text-xs text-[#78716c]">/</span>
        <span class="text-xs text-[#f5f5f4]">{activeNotePath}</span>
      {/if}
    </div>
    <div class="flex items-center gap-4 text-xs text-[#a8a29e]">
      <span>{saveStatus}</span>
    </div>
  </header>

  <!-- Workspace Body -->
  <div class="flex-1 flex overflow-hidden">
    <!-- Sidebar -->
    <Sidebar
      {notebooks}
      activeNotebookId={activeNotebook ? activeNotebook.id : ''}
      {fileTree}
      {activeNotePath}
      onSelectNotebook={selectNotebook}
      onSelectNote={selectNote}
      onCreateNote={handleCreateNote}
      onAddNotebook={handleAddNotebook}
      onOpenSettings={() => (showSettingsModal = true)}
    />

    <!-- Main Note View & Editor -->
    <main class="flex-1 flex flex-col overflow-hidden bg-[#1c1917]">
      {#if activeNote}
        <div class="flex-1 overflow-y-auto px-8 py-6 max-w-4xl w-full mx-auto">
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
</div>
