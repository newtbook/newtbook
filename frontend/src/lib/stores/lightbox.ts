import { writable } from 'svelte/store';

export interface LightboxState {
  isOpen: boolean;
  title: string;
  type: 'svg' | 'canvas' | 'image';
  content: string; // SVG string or data URL
}

export const lightboxStore = writable<LightboxState>({
  isOpen: false,
  title: '',
  type: 'svg',
  content: '',
});

export function openLightbox(title: string, type: 'svg' | 'canvas' | 'image', content: string) {
  lightboxStore.set({
    isOpen: true,
    title,
    type,
    content,
  });
}

export function closeLightbox() {
  lightboxStore.update((s) => ({ ...s, isOpen: false }));
}
