import type { ConflictDetail, FileNode, GitStatusSummary, NoteDetail, ResolvedNotebook, TagSummary } from './types';

export async function fetchNotebooks(): Promise<ResolvedNotebook[]> {
  const res = await fetch('/api/notebooks');
  if (!res.ok) throw new Error('Failed to fetch notebooks');
  return res.json();
}

export async function addNotebook(name: string, path: string): Promise<ResolvedNotebook> {
  const res = await fetch('/api/notebooks', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ name, path }),
  });
  if (!res.ok) throw new Error('Failed to create notebook');
  return res.json();
}

export async function fetchVaultTree(notebookId: string): Promise<FileNode[]> {
  const res = await fetch(`/api/notebooks/${notebookId}/tree`);
  if (!res.ok) throw new Error('Failed to fetch file tree');
  return res.json();
}

export async function fetchTags(notebookId: string): Promise<TagSummary[]> {
  const res = await fetch(`/api/notebooks/${notebookId}/tags`);
  if (!res.ok) throw new Error('Failed to fetch tags');
  return res.json();
}

export async function fetchNote(notebookId: string, path: string): Promise<NoteDetail> {
  const res = await fetch(`/api/notebooks/${notebookId}/notes/${path}`);
  if (!res.ok) throw new Error(`Failed to fetch note ${path}`);
  return res.json();
}

export async function saveNote(notebookId: string, path: string, content: string): Promise<void> {
  const res = await fetch(`/api/notebooks/${notebookId}/notes/${path}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ content }),
  });
  if (!res.ok) throw new Error('Failed to save note');
}

export async function deleteNote(notebookId: string, path: string): Promise<void> {
  const res = await fetch(`/api/notebooks/${notebookId}/notes/${path}`, {
    method: 'DELETE',
  });
  if (!res.ok) throw new Error('Failed to delete note');
}

export async function renameNote(
  notebookId: string,
  oldPath: string,
  newPath: string
): Promise<void> {
  const res = await fetch(`/api/notebooks/${notebookId}/rename`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ old_path: oldPath, new_path: newPath }),
  });
  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: 'Failed to rename note' }));
    throw new Error(err.error || 'Failed to rename note');
  }
}

// Git APIs
export async function fetchGitStatus(notebookId: string): Promise<GitStatusSummary> {
  const res = await fetch(`/api/notebooks/${notebookId}/git/status`);
  if (!res.ok) throw new Error('Failed to fetch Git status');
  return res.json();
}

export async function commitAndPush(notebookId: string, message: string): Promise<void> {
  const res = await fetch(`/api/notebooks/${notebookId}/git/commit`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ message }),
  });
  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: 'Git commit/push failed' }));
    throw new Error(err.error || 'Git commit/push failed');
  }
}

export async function fetchGitConflict(notebookId: string, file: string): Promise<ConflictDetail> {
  const res = await fetch(`/api/notebooks/${notebookId}/git/conflict?file=${encodeURIComponent(file)}`);
  if (!res.ok) throw new Error('Failed to fetch conflict details');
  return res.json();
}

export async function resolveGitConflict(
  notebookId: string,
  path: string,
  merged_content: string
): Promise<void> {
  const res = await fetch(`/api/notebooks/${notebookId}/git/conflict`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ path, merged_content }),
  });
  if (!res.ok) throw new Error('Failed to resolve conflict');
}

// Settings APIs
import type { SettingsResponse, UpdateSettingPayload } from './types';

export async function fetchSettings(notebookId?: string): Promise<SettingsResponse> {
  const url = notebookId ? `/api/settings?notebook_id=${encodeURIComponent(notebookId)}` : '/api/settings';
  const res = await fetch(url);
  if (!res.ok) throw new Error('Failed to fetch settings');
  return res.json();
}

export async function updateSetting(payload: UpdateSettingPayload): Promise<{ namespace: string; key: string; evaluated_value: any }> {
  const res = await fetch('/api/settings', {
    method: 'PATCH',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload),
  });
  if (!res.ok) {
    const err = await res.json().catch(() => ({ error: 'Failed to update setting' }));
    throw new Error(err.error || 'Failed to update setting');
  }
  return res.json();
}

