import { writable, get } from 'svelte/store';
import type { SettingDefinition, SettingsResponse } from '../types';
import { fetchSettings, updateSetting as apiUpdateSetting } from '../api';

export type EvaluatedSettings = Record<string, Record<string, any>>;

export const settings = writable<EvaluatedSettings>({
  core: {
    editor_font_size: 14,
    line_wrapping: true,
    vim_mode: false,
    git_auto_pull_interval: 300,
    default_note: '',
    show_line_numbers: false,
  },
});

export const settingsSchemas = writable<SettingDefinition[]>([]);
export const globalSettings = writable<Record<string, Record<string, any>>>({});
export const notebookOverrides = writable<Record<string, Record<string, any>>>({});

type SettingChangeCallback = (value: any, namespace?: string) => void;
const listeners = new Map<string, Set<SettingChangeCallback>>();

export function subscribeSettingChange(key: string, callback: SettingChangeCallback): () => void {
  if (!listeners.has(key)) {
    listeners.set(key, new Set());
  }
  listeners.get(key)!.add(callback);
  return () => {
    listeners.get(key)?.delete(callback);
  };
}

export function notifySettingChange(namespace: string, key: string, value: any) {
  // Update Svelte store
  settings.update((current) => {
    const ns = current[namespace] || {};
    return {
      ...current,
      [namespace]: {
        ...ns,
        [key]: value,
      },
    };
  });

  // Notify registered callbacks
  const keyListeners = listeners.get(key);
  if (keyListeners) {
    keyListeners.forEach((cb) => cb(value, namespace));
  }
}

export async function refreshSettings(notebookId?: string): Promise<SettingsResponse> {
  const resp = await fetchSettings(notebookId);
  settingsSchemas.set(resp.schemas);
  globalSettings.set(resp.global_settings || {});
  notebookOverrides.set(resp.notebook_overrides || {});
  settings.set(resp.evaluated || {});
  return resp;
}

export function getEvaluatedSetting(key: string, namespace = 'core'): any {
  const all = get(settings);
  return all[namespace]?.[key];
}
