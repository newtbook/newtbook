import {
  Decoration,
  type DecorationSet,
  EditorView,
  ViewPlugin,
  type ViewUpdate,
  WidgetType,
} from '@codemirror/view';
import { type Extension, RangeSetBuilder } from '@codemirror/state';
import { syntaxTree } from '@codemirror/language';
import { pluginRegistry } from '../plugins/registry';
import { isDiagramLanguage } from './diagrams/registry';
import { DiagramContainerWidget } from './diagrams/DiagramContainerWidget';

class CheckboxWidget extends WidgetType {
  constructor(readonly checked: boolean, readonly pos: number) {
    super();
  }

  toDOM(view: EditorView): HTMLElement {
    const input = document.createElement('input');
    input.type = 'checkbox';
    input.checked = this.checked;
    input.className = 'cm-task-checkbox cursor-pointer mr-1 align-middle accent-emerald-500';
    input.onclick = (e) => {
      e.preventDefault();
      const change = this.checked ? ' ' : 'x';
      view.dispatch({
        changes: { from: this.pos + 1, to: this.pos + 2, insert: change },
      });
    };
    return input;
  }
}

class WikilinkWidget extends WidgetType {
  constructor(
    readonly target: string,
    readonly displayText: string,
    readonly onNavigate: (target: string) => void
  ) {
    super();
  }

  toDOM(): HTMLElement {
    const span = document.createElement('span');
    span.className = 'cm-wikilink';
    span.textContent = this.displayText;
    span.title = `Open [[${this.target}]]`;
    span.onclick = (e) => {
      e.preventDefault();
      e.stopPropagation();
      this.onNavigate(this.target);
    };
    return span;
  }
}

class HorizontalRuleWidget extends WidgetType {
  toDOM(): HTMLElement {
    const hr = document.createElement('hr');
    hr.className = 'cm-hr-divider';
    return hr;
  }
}

class CustomCodeblockWidget extends WidgetType {
  constructor(readonly lang: string, readonly code: string) {
    super();
  }

  eq(other: CustomCodeblockWidget): boolean {
    return other.lang === this.lang && other.code === this.code;
  }

  toDOM(): HTMLElement {
    const container = document.createElement('div');
    container.className = 'cm-custom-codeblock my-3';
    const renderer = pluginRegistry.codeblockRenderers.get(this.lang.toLowerCase());
    if (renderer) {
      renderer(container, this.code);
    } else {
      container.textContent = this.code;
    }
    return container;
  }
}

class CodeBlockHeaderWidget extends WidgetType {
  constructor(readonly lang: string, readonly code: string) {
    super();
  }

  eq(other: CodeBlockHeaderWidget): boolean {
    return this.lang === other.lang && this.code === other.code;
  }

  toDOM(): HTMLElement {
    const header = document.createElement('div');
    header.className = 'cm-codeblock-header select-none';

    // Left: Language badge
    const langSpan = document.createElement('span');
    langSpan.className = 'cm-codeblock-lang font-mono text-[11px] leading-tight';
    if (this.lang && this.lang.trim().length > 0) {
      langSpan.textContent = this.lang;
      langSpan.className += ' text-[#a8a29e] font-semibold tracking-wide';
    } else {
      langSpan.textContent = 'plain text';
      langSpan.className += ' italic text-[#78716c]';
    }
    header.appendChild(langSpan);

    // Right: Copy button (text-only, compact)
    const copyBtn = document.createElement('button');
    copyBtn.type = 'button';
    copyBtn.className =
      'cm-codeblock-copy-btn text-[11px] leading-tight text-[#a8a29e] hover:text-[#f5f5f4] px-1.5 py-0.5 rounded hover:bg-[#292524] transition-colors cursor-pointer';
    copyBtn.textContent = 'Copy';

    copyBtn.onmousedown = (e) => {
      e.preventDefault();
      e.stopPropagation();
    };

    copyBtn.onclick = async (e) => {
      e.preventDefault();
      e.stopPropagation();

      try {
        if (navigator?.clipboard?.writeText) {
          await navigator.clipboard.writeText(this.code);
        } else {
          const textarea = document.createElement('textarea');
          textarea.value = this.code;
          textarea.style.position = 'fixed';
          textarea.style.opacity = '0';
          document.body.appendChild(textarea);
          textarea.select();
          document.execCommand('copy');
          document.body.removeChild(textarea);
        }
        copyBtn.textContent = 'Copied!';
        copyBtn.classList.add('text-emerald-400');
        setTimeout(() => {
          copyBtn.textContent = 'Copy';
          copyBtn.classList.remove('text-emerald-400');
        }, 2000);
      } catch (err) {
        console.error('Failed to copy code snippet:', err);
      }
    };

    header.appendChild(copyBtn);
    return header;
  }
}

export function createLivePreviewPlugin(onNavigate: (target: string) => void): Extension {
  return ViewPlugin.fromClass(
    class {
      decorations: DecorationSet;

      constructor(view: EditorView) {
        this.decorations = this.buildDecorations(view);
      }

      update(update: ViewUpdate) {
        if (update.docChanged || update.viewportChanged || update.selectionSet) {
          this.decorations = this.buildDecorations(update.view);
        }
      }

      buildDecorations(view: EditorView): DecorationSet {
        const builder = new RangeSetBuilder<Decoration>();
        const selection = view.state.selection.main;
        const lineDecorations: { pos: number; deco: Decoration }[] = [];
        const inlineDecorations: { from: number; to: number; deco: Decoration }[] = [];
        const seenLines = new Set<number>();
        const tree = syntaxTree(view.state);

        for (const { from, to } of view.visibleRanges) {
          tree.iterate({
            from,
            to,
            enter: (node) => {
              // 1. Headings: ATXHeading1 to ATXHeading6
              if (node.name.startsWith('ATXHeading')) {
                const level = parseInt(node.name.replace('ATXHeading', '')) || 1;
                const line = view.state.doc.lineAt(node.from);
                if (!seenLines.has(line.from)) {
                  seenLines.add(line.from);
                  lineDecorations.push({
                    pos: line.from,
                    deco: Decoration.line({
                      attributes: { class: `cm-heading cm-heading-${level}` },
                    }),
                  });
                }
                const cursorOnLine = selection.from <= line.to && selection.to >= line.from;
                const spaceLen =
                  view.state.doc.sliceString(node.from + level, node.from + level + 1) === ' '
                    ? 1
                    : 0;
                const markEnd = node.from + level + spaceLen;

                if (!cursorOnLine) {
                  inlineDecorations.push({
                    from: node.from,
                    to: markEnd,
                    deco: Decoration.replace({}),
                  });
                } else {
                  inlineDecorations.push({
                    from: node.from,
                    to: markEnd,
                    deco: Decoration.mark({ class: 'cm-formatting' }),
                  });
                }
              }

              // 2. Strong Emphasis: **bold** or __bold__
              else if (node.name === 'StrongEmphasis') {
                const cursorTouches = selection.from <= node.to && selection.to >= node.from;
                if (node.to - node.from > 4) {
                  inlineDecorations.push({
                    from: node.from + 2,
                    to: node.to - 2,
                    deco: Decoration.mark({ class: 'cm-bold' }),
                  });
                  if (!cursorTouches) {
                    inlineDecorations.push({
                      from: node.from,
                      to: node.from + 2,
                      deco: Decoration.replace({}),
                    });
                    inlineDecorations.push({
                      from: node.to - 2,
                      to: node.to,
                      deco: Decoration.replace({}),
                    });
                  } else {
                    inlineDecorations.push({
                      from: node.from,
                      to: node.from + 2,
                      deco: Decoration.mark({ class: 'cm-formatting' }),
                    });
                    inlineDecorations.push({
                      from: node.to - 2,
                      to: node.to,
                      deco: Decoration.mark({ class: 'cm-formatting' }),
                    });
                  }
                }
              }

              // 3. Emphasis: *italic* or _italic_
              else if (node.name === 'Emphasis') {
                const cursorTouches = selection.from <= node.to && selection.to >= node.from;
                if (node.to - node.from > 2) {
                  inlineDecorations.push({
                    from: node.from + 1,
                    to: node.to - 1,
                    deco: Decoration.mark({ class: 'cm-italic' }),
                  });
                  if (!cursorTouches) {
                    inlineDecorations.push({
                      from: node.from,
                      to: node.from + 1,
                      deco: Decoration.replace({}),
                    });
                    inlineDecorations.push({
                      from: node.to - 1,
                      to: node.to,
                      deco: Decoration.replace({}),
                    });
                  } else {
                    inlineDecorations.push({
                      from: node.from,
                      to: node.from + 1,
                      deco: Decoration.mark({ class: 'cm-formatting' }),
                    });
                    inlineDecorations.push({
                      from: node.to - 1,
                      to: node.to,
                      deco: Decoration.mark({ class: 'cm-formatting' }),
                    });
                  }
                }
              }

              // 4. Inline Code: `code`
              else if (node.name === 'InlineCode') {
                const cursorTouches = selection.from <= node.to && selection.to >= node.from;
                const text = view.state.doc.sliceString(node.from, node.to);
                const match = text.match(/^(`+)/);
                const delimLen = match ? match[1].length : 1;
                if (node.to - node.from > delimLen * 2) {
                  inlineDecorations.push({
                    from: node.from + delimLen,
                    to: node.to - delimLen,
                    deco: Decoration.mark({ class: 'cm-inline-code' }),
                  });
                  if (!cursorTouches) {
                    inlineDecorations.push({
                      from: node.from,
                      to: node.from + delimLen,
                      deco: Decoration.replace({}),
                    });
                    inlineDecorations.push({
                      from: node.to - delimLen,
                      to: node.to,
                      deco: Decoration.replace({}),
                    });
                  } else {
                    inlineDecorations.push({
                      from: node.from,
                      to: node.from + delimLen,
                      deco: Decoration.mark({ class: 'cm-formatting' }),
                    });
                    inlineDecorations.push({
                      from: node.to - delimLen,
                      to: node.to,
                      deco: Decoration.mark({ class: 'cm-formatting' }),
                    });
                  }
                }
              }

              // 5. Strikethrough: ~~strikethrough~~
              else if (node.name === 'Strikethrough') {
                const cursorTouches = selection.from <= node.to && selection.to >= node.from;
                if (node.to - node.from > 4) {
                  inlineDecorations.push({
                    from: node.from + 2,
                    to: node.to - 2,
                    deco: Decoration.mark({ class: 'cm-strikethrough' }),
                  });
                  if (!cursorTouches) {
                    inlineDecorations.push({
                      from: node.from,
                      to: node.from + 2,
                      deco: Decoration.replace({}),
                    });
                    inlineDecorations.push({
                      from: node.to - 2,
                      to: node.to,
                      deco: Decoration.replace({}),
                    });
                  } else {
                    inlineDecorations.push({
                      from: node.from,
                      to: node.from + 2,
                      deco: Decoration.mark({ class: 'cm-formatting' }),
                    });
                    inlineDecorations.push({
                      from: node.to - 2,
                      to: node.to,
                      deco: Decoration.mark({ class: 'cm-formatting' }),
                    });
                  }
                }
              }

              // 6. Blockquote: > quote
              else if (node.name === 'Blockquote') {
                let cur = view.state.doc.lineAt(node.from);
                const endLine = view.state.doc.lineAt(node.to);
                while (cur.number <= endLine.number) {
                  if (!seenLines.has(cur.from)) {
                    seenLines.add(cur.from);
                    lineDecorations.push({
                      pos: cur.from,
                      deco: Decoration.line({ attributes: { class: 'cm-blockquote' } }),
                    });
                  }
                  if (cur.number === endLine.number) break;
                  cur = view.state.doc.line(cur.number + 1);
                }
              } else if (node.name === 'QuoteMark') {
                const line = view.state.doc.lineAt(node.from);
                const cursorOnLine = selection.from <= line.to && selection.to >= line.from;
                const spaceLen =
                  view.state.doc.sliceString(node.to, node.to + 1) === ' ' ? 1 : 0;
                if (!cursorOnLine) {
                  inlineDecorations.push({
                    from: node.from,
                    to: node.to + spaceLen,
                    deco: Decoration.replace({}),
                  });
                } else {
                  inlineDecorations.push({
                    from: node.from,
                    to: node.to + spaceLen,
                    deco: Decoration.mark({
                      class: 'cm-formatting text-emerald-400 font-bold',
                    }),
                  });
                }
              }

              // 7. Horizontal Rule: ---
              else if (node.name === 'HorizontalRule') {
                const line = view.state.doc.lineAt(node.from);
                const cursorOnLine = selection.from <= line.to && selection.to >= line.from;
                if (!cursorOnLine) {
                  inlineDecorations.push({
                    from: node.from,
                    to: node.to,
                    deco: Decoration.replace({ widget: new HorizontalRuleWidget() }),
                  });
                } else {
                  inlineDecorations.push({
                    from: node.from,
                    to: node.to,
                    deco: Decoration.mark({ class: 'cm-formatting' }),
                  });
                }
              }

              // 8. TaskMarker: [ ] or [x]
              else if (node.name === 'TaskMarker') {
                const text = view.state.doc.sliceString(node.from, node.to);
                const isChecked = text.toLowerCase() === '[x]';
                inlineDecorations.push({
                  from: node.from,
                  to: node.to,
                  deco: Decoration.replace({
                    widget: new CheckboxWidget(isChecked, node.from),
                  }),
                });
              }

              // 9. FencedCode: ```lang ... ```
              else if (node.name === 'FencedCode') {
                const text = view.state.doc.sliceString(node.from, node.to);
                const match = text.match(/^```([a-zA-Z0-9_-]+)\r?\n([\s\S]*?)\r?\n```$/);
                if (match) {
                  const customLang = match[1].toLowerCase();
                  if (pluginRegistry.codeblockRenderers.has(customLang)) {
                    const cursorTouches = selection.from <= node.to && selection.to >= node.from;
                    if (!cursorTouches) {
                      const firstLine = view.state.doc.lineAt(node.from);
                      const endLine = view.state.doc.lineAt(node.to);

                      // 1. Replace opening fence line with CustomCodeblockWidget
                      inlineDecorations.push({
                        from: firstLine.from,
                        to: firstLine.to,
                        deco: Decoration.replace({
                          widget: new CustomCodeblockWidget(customLang, match[2]),
                        }),
                      });
                      if (!seenLines.has(firstLine.from)) {
                        seenLines.add(firstLine.from);
                        lineDecorations.push({
                          pos: firstLine.from,
                          deco: Decoration.line({
                            attributes: { class: 'cm-custom-codeblock-line' },
                          }),
                        });
                      }

                      // 2. Collapse subsequent lines within the custom codeblock
                      let curNum = firstLine.number + 1;
                      while (curNum <= endLine.number) {
                        const curLine = view.state.doc.line(curNum);
                        inlineDecorations.push({
                          from: curLine.from,
                          to: curLine.to,
                          deco: Decoration.replace({}),
                        });
                        if (!seenLines.has(curLine.from)) {
                          seenLines.add(curLine.from);
                          lineDecorations.push({
                            pos: curLine.from,
                            deco: Decoration.line({
                              attributes: { class: 'cm-custom-codeblock-hidden' },
                            }),
                          });
                        }
                        curNum++;
                      }

                      return false;
                    }
                  }
                }

                const firstLine = view.state.doc.lineAt(node.from);
                const endLine = view.state.doc.lineAt(node.to);
                const cursorTouches = selection.from <= node.to && selection.to >= node.from;
                const hasClosingFence =
                  endLine.number > firstLine.number && endLine.text.trim().startsWith('```');

                // Extract language tag from opening line
                const langMatch = firstLine.text.match(/^```([a-zA-Z0-9_+#.-]*)/);
                const lang = langMatch && langMatch[1] ? langMatch[1].trim() : '';

                // Check for built-in client-side diagram languages
                if (isDiagramLanguage(lang)) {
                  if (!cursorTouches && hasClosingFence) {
                    const codeStart = Math.min(firstLine.to + 1, view.state.doc.length);
                    const codeEnd = Math.max(codeStart, endLine.from - 1);
                    const codeText = view.state.doc.sliceString(codeStart, codeEnd);

                    // 1. Replace opening line with DiagramContainerWidget
                    inlineDecorations.push({
                      from: firstLine.from,
                      to: firstLine.to,
                      deco: Decoration.replace({
                        widget: new DiagramContainerWidget(lang, codeText, node.from, node.to),
                      }),
                    });
                    if (!seenLines.has(firstLine.from)) {
                      seenLines.add(firstLine.from);
                      lineDecorations.push({
                        pos: firstLine.from,
                        deco: Decoration.line({
                          attributes: { class: 'cm-custom-codeblock-line' },
                        }),
                      });
                    }

                    // 2. Hide inner and closing fence lines
                    let curNum = firstLine.number + 1;
                    while (curNum <= endLine.number) {
                      const curLine = view.state.doc.line(curNum);
                      inlineDecorations.push({
                        from: curLine.from,
                        to: curLine.to,
                        deco: Decoration.replace({}),
                      });
                      if (!seenLines.has(curLine.from)) {
                        seenLines.add(curLine.from);
                        lineDecorations.push({
                          pos: curLine.from,
                          deco: Decoration.line({
                            attributes: { class: 'cm-custom-codeblock-hidden' },
                          }),
                        });
                      }
                      curNum++;
                    }

                    return false;
                  }
                }

                if (!cursorTouches && hasClosingFence) {
                  // View mode:
                  // 1. Calculate code snippet for clipboard copy
                  const codeStart = Math.min(firstLine.to + 1, view.state.doc.length);
                  const codeEnd = Math.max(codeStart, endLine.from - 1);
                  const codeText = view.state.doc.sliceString(codeStart, codeEnd);

                  // 2. Replace opening fence line with header widget
                  inlineDecorations.push({
                    from: firstLine.from,
                    to: firstLine.to,
                    deco: Decoration.replace({
                      widget: new CodeBlockHeaderWidget(lang, codeText),
                    }),
                  });
                  if (!seenLines.has(firstLine.from)) {
                    seenLines.add(firstLine.from);
                    lineDecorations.push({
                      pos: firstLine.from,
                      deco: Decoration.line({
                        attributes: { class: 'cm-codeblock-line cm-codeblock-header-line' },
                      }),
                    });
                  }

                  // 3. Style inner lines
                  let curNum = firstLine.number + 1;
                  while (curNum < endLine.number) {
                    const curLine = view.state.doc.line(curNum);
                    if (!seenLines.has(curLine.from)) {
                      seenLines.add(curLine.from);
                      lineDecorations.push({
                        pos: curLine.from,
                        deco: Decoration.line({
                          attributes: { class: 'cm-codeblock-line' },
                        }),
                      });
                    }
                    curNum++;
                  }

                  // 4. Hide closing fence line
                  inlineDecorations.push({
                    from: endLine.from,
                    to: endLine.to,
                    deco: Decoration.replace({}),
                  });
                  if (!seenLines.has(endLine.from)) {
                    seenLines.add(endLine.from);
                    lineDecorations.push({
                      pos: endLine.from,
                      deco: Decoration.line({
                        attributes: { class: 'cm-codeblock-close-line' },
                      }),
                    });
                  }
                } else {
                  // Edit mode (or unclosed fence): show raw lines
                  let cur = firstLine;
                  while (cur.number <= endLine.number) {
                    if (!seenLines.has(cur.from)) {
                      seenLines.add(cur.from);
                      let cls = 'cm-codeblock-line';
                      if (cur.number === firstLine.number) {
                        cls += ' cm-codeblock-first-line';
                      }
                      if (cur.number === endLine.number && hasClosingFence) {
                        cls += ' cm-codeblock-last-line';
                      }
                      lineDecorations.push({
                        pos: cur.from,
                        deco: Decoration.line({
                          attributes: { class: cls },
                        }),
                      });
                    }
                    if (cur.number === endLine.number) break;
                    cur = view.state.doc.line(cur.number + 1);
                  }
                }

                return false;
              }
            },
          });

          // 10. Wikilinks: [[target|display]] or [[target]]
          const rangeText = view.state.doc.sliceString(from, to);
          const wikiRegex = /\[\[([^\]|#]+)(?:#[^\]|]+)?(?:\|([^\]]+))?\]\]/g;
          let wMatch;
          while ((wMatch = wikiRegex.exec(rangeText)) !== null) {
            const matchStart = from + wMatch.index;
            const matchEnd = matchStart + wMatch[0].length;
            const cursorTouches = selection.from <= matchEnd && selection.to >= matchStart;

            if (!cursorTouches) {
              const target = wMatch[1].trim();
              const display = wMatch[2] ? wMatch[2].trim() : target;
              inlineDecorations.push({
                from: matchStart,
                to: matchEnd,
                deco: Decoration.replace({
                  widget: new WikilinkWidget(target, display, onNavigate),
                }),
              });
            } else {
              inlineDecorations.push({
                from: matchStart,
                to: matchEnd,
                deco: Decoration.mark({ class: 'cm-wikilink' }),
              });
            }
          }
        }

        // Combine and sort decorations ascending by from and startSide
        const all: { from: number; to: number; deco: Decoration }[] = [
          ...lineDecorations.map((ld) => ({ from: ld.pos, to: ld.pos, deco: ld.deco })),
          ...inlineDecorations,
        ];

        all.sort((a, b) => {
          if (a.from !== b.from) return a.from - b.from;
          return a.deco.startSide - b.deco.startSide;
        });

        // Ensure non-overlapping replace decorations
        let lastReplaceTo = -1;
        for (const item of all) {
          const isReplace =
            item.to > item.from &&
            (item.deco.spec.widget !== undefined ||
              (item.deco.spec.class === undefined && item.deco.spec.attributes === undefined));
          if (isReplace && item.from < lastReplaceTo) {
            continue;
          }
          builder.add(item.from, item.to, item.deco);
          if (isReplace && item.to > lastReplaceTo) {
            lastReplaceTo = item.to;
          }
        }

        return builder.finish();
      }
    },
    {
      decorations: (v) => v.decorations,
    }
  );
}
