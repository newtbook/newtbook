import { writable } from 'svelte/store';

export interface ExcalidrawModalState {
  isOpen: boolean;
  code: string;
  onSave: ((newCode: string) => void) | null;
}

export const excalidrawModalStore = writable<ExcalidrawModalState>({
  isOpen: false,
  code: '',
  onSave: null,
});

export function openExcalidrawModal(code: string, onSave: (newCode: string) => void) {
  excalidrawModalStore.set({
    isOpen: true,
    code,
    onSave,
  });
}

export function closeExcalidrawModal() {
  excalidrawModalStore.update((s) => ({ ...s, isOpen: false, onSave: null }));
}
