export interface GitConfig {
  enabled: boolean;
  remote: string;
  branch: string;
  auto_pull_interval_secs: number;
}

export interface ResolvedNotebook {
  id: string;
  name: string;
  path: string;
  git: GitConfig;
  default_note?: string;
}

export interface FileNode {
  name: string;
  path: string;
  is_dir: boolean;
  children?: FileNode[];
  size?: number;
}

export interface NoteDetail {
  path: string;
  content: string;
  frontmatter_yaml?: string;
  body: string;
  created_at?: string;
  updated_at?: string;
  tags?: string[];
}

export interface TagNoteRef {
  path: string;
  title: string;
  tags: string[];
}

export interface TagSummary {
  tag: string;
  count: number;
  notes: TagNoteRef[];
}

export interface GitStatusSummary {
  enabled: boolean;
  branch: string;
  is_dirty: boolean;
  modified: string[];
  untracked: string[];
  has_conflicts: boolean;
  conflicted_files: string[];
}

export interface ConflictDetail {
  path: string;
  ours: string;
  theirs: string;
  current: string;
}

export interface SettingSelectOption {
  label: string;
  value: string;
}

export type SettingType = 'string' | 'number' | 'boolean' | 'select' | 'string_list';
export type SettingScope = 'global_only' | 'global_with_override' | 'project_only';

export interface SettingDefinition {
  namespace: string;
  key: string;
  label: string;
  description: string;
  type: SettingType;
  scope: SettingScope;
  default: any;
  options?: SettingSelectOption[];
  min?: number;
  max?: number;
}

export interface SettingsResponse {
  schemas: SettingDefinition[];
  global_settings: Record<string, Record<string, any>>;
  notebook_overrides?: Record<string, Record<string, any>> | null;
  evaluated: Record<string, Record<string, any>>;
}

export interface UpdateSettingPayload {
  target_scope: 'global' | 'notebook';
  notebook_id?: string;
  namespace: string;
  key: string;
  value?: any;
}

