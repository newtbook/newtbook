<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { EditorView, keymap, drawSelection, dropCursor } from '@codemirror/view';
  import { Compartment, EditorState } from '@codemirror/state';
  import { defaultKeymap, history, historyKeymap } from '@codemirror/commands';
  import { markdown } from '@codemirror/lang-markdown';
  import { GFM, Table, TaskList, Strikethrough } from '@lezer/markdown';
  import { syntaxHighlighting, HighlightStyle } from '@codemirror/language';
  import { languages } from '@codemirror/language-data';
  import { tags as t } from '@lezer/highlight';
  import { createLivePreviewPlugin } from '../editor/livePreview';
  import { settings } from '../stores/settings';

  export let content: string = '';
  export let onChange: (newContent: string) => void;
  export let onNavigate: (target: string) => void;

  let container: HTMLDivElement;
  let view: EditorView | null = null;
  let isInternalUpdate = false;

  const fontSizeCompartment = new Compartment();
  const lineWrappingCompartment = new Compartment();
  let lastFontSize = 14;
  let lastWrapping = true;

  const newtbookHighlightStyle = HighlightStyle.define([
    { tag: t.heading1, fontSize: '1.875rem', fontWeight: '800', color: '#fafaf9' },
    { tag: t.heading2, fontSize: '1.5rem', fontWeight: '700', color: '#f5f5f4' },
    { tag: t.heading3, fontSize: '1.25rem', fontWeight: '600', color: '#e7e5e4' },
    { tag: t.heading4, fontSize: '1.125rem', fontWeight: '600', color: '#e7e5e4' },
    { tag: t.heading5, fontSize: '1rem', fontWeight: '600', color: '#d6d3d1' },
    { tag: t.heading6, fontSize: '0.875rem', fontWeight: '600', color: '#a8a29e' },
    { tag: t.strong, fontWeight: '700', color: '#fafaf9' },
    { tag: t.emphasis, fontStyle: 'italic', color: '#e7e5e4' },
    { tag: t.strikethrough, textDecoration: 'line-through', color: '#a8a29e' },
    { tag: t.monospace, color: '#6ee7b7' },
    { tag: t.keyword, color: '#f43f5e' },
    { tag: [t.atom, t.bool, t.url, t.contentSeparator, t.labelName], color: '#38bdf8' },
    { tag: [t.literal, t.inserted], color: '#34d399' },
    { tag: [t.string, t.deleted], color: '#fbbf24' },
    { tag: [t.regexp, t.escape, t.special(t.string)], color: '#fb923c' },
    { tag: t.definition(t.variableName), color: '#60a5fa' },
    { tag: t.local(t.variableName), color: '#e2e8f0' },
    { tag: [t.typeName, t.namespace], color: '#a78bfa' },
    { tag: t.className, color: '#f472b6' },
    { tag: [t.special(t.variableName), t.macroName], color: '#c084fc' },
    { tag: t.definition(t.propertyName), color: '#38bdf8' },
    { tag: t.comment, color: '#78716c', fontStyle: 'italic' },
    { tag: t.meta, color: '#a8a29e' },
  ]);

  onMount(() => {
    const livePreview = createLivePreviewPlugin(onNavigate);

    const updateListener = EditorView.updateListener.of((update) => {
      if (update.docChanged && !isInternalUpdate) {
        const text = update.state.doc.toString();
        onChange(text);
      }
    });

    const theme = EditorView.theme({
      '&': {
        height: '100%',
        fontSize: '15px',
        backgroundColor: '#1c1917',
        color: '#f5f5f4',
      },
      '.cm-content': {
        fontFamily: 'inherit',
        padding: '16px 24px',
        lineHeight: '1.7',
        caretColor: '#10b981',
      },
      '.cm-cursor, .cm-cursor-primary': {
        borderLeftColor: '#10b981 !important',
        borderLeftWidth: '2px !important',
      },
      '.cm-dropCursor': {
        borderLeftColor: '#10b981 !important',
        borderLeftWidth: '2px !important',
      },
      '&.cm-focused .cm-selectionBackground, .cm-selectionBackground': {
        backgroundColor: '#383431 !important',
      },
      '.cm-activeLine': {
        backgroundColor: 'transparent',
      },
      '.cm-gutters': {
        display: 'none',
      },
    });

    lastFontSize = $settings.core?.editor_font_size || 14;
    lastWrapping = $settings.core?.line_wrapping !== false;

    const state = EditorState.create({
      doc: content,
      extensions: [
        fontSizeCompartment.of(
          EditorView.theme({
            '&': {
              fontSize: `${lastFontSize}px`,
            },
          })
        ),
        lineWrappingCompartment.of(lastWrapping ? EditorView.lineWrapping : []),
        history(),
        keymap.of([...defaultKeymap, ...historyKeymap]),
        drawSelection(),
        dropCursor(),
        markdown({
          codeLanguages: languages,
          extensions: [GFM, Table, TaskList, Strikethrough],
        }),
        syntaxHighlighting(newtbookHighlightStyle),
        livePreview,
        updateListener,
        theme,
      ],
    });

    view = new EditorView({
      state,
      parent: container,
    });
  });

  onDestroy(() => {
    if (view) {
      view.destroy();
      view = null;
    }
  });

  $: if (view && $settings.core) {
    const newSize = $settings.core.editor_font_size || 14;
    const newWrap = $settings.core.line_wrapping !== false;
    if (newSize !== lastFontSize || newWrap !== lastWrapping) {
      lastFontSize = newSize;
      lastWrapping = newWrap;
      view.dispatch({
        effects: [
          fontSizeCompartment.reconfigure(
            EditorView.theme({
              '&': {
                fontSize: `${newSize}px`,
              },
            })
          ),
          lineWrappingCompartment.reconfigure(newWrap ? EditorView.lineWrapping : []),
        ],
      });
    }
  }

  $: if (view && content !== view.state.doc.toString()) {
    isInternalUpdate = true;
    view.dispatch({
      changes: { from: 0, to: view.state.doc.length, insert: content },
    });
    isInternalUpdate = false;
  }
</script>

<div class="h-full w-full overflow-y-auto" bind:this={container}></div>
