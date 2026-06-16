# YVIM Exhaustive File Tree

> Last updated: 2026-06-15
>
> This document describes the intended exhaustive file layout of the yvim workspace.
> Directories marked `(planned)` do not yet exist but are part of the target architecture.

```
yvim/
├── AGENTS.md                          # Agent coding conventions (project root)
├── ARCHITECTURE.md                    # High-level architecture & design doc
├── Cargo.lock                         # Workspace lockfile
├── Cargo.toml                         # Workspace root manifest
├── README.md                          # Human-facing project overview
├── benches/                           # Criterion benchmarks
│   ├── Cargo.toml
│   ├── rope.rs                        # Rope edit/iteration benchmarks
│   ├── renderer.rs                    # Grid diff/render benchmarks
│   ├── picker.rs                      # Fuzzy scoring benchmarks
│   └── motions.rs                     # Vim motion benchmarks
├── crates/                            # Workspace crates
│   ├── yvim_api/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── api.rs                 # nvim-compatible API methods
│   │       ├── error.rs
│   │       └── rpc.rs                 # JSON-RPC request handlers
│   ├── yvim_bin/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── editor.rs              # Main editor coordinator
│   │       ├── editor/
│   │       │   ├── commands.rs
│   │       │   ├── edit.rs
│   │       │   ├── operator.rs
│   │       │   ├── input/
│   │       │   │   ├── command.rs
│   │       │   │   ├── insert.rs
│   │       │   │   ├── normal.rs
│   │       │   │   ├── normal/
│   │       │   │   │   └── motions.rs
│   │       │   │   ├── operator.rs
│   │       │   │   ├── operator/
│   │       │   │   │   └── (pending).rs
│   │       │   │   └── visual.rs
│   │       │   ├── lsp/
│   │       │   │   ├── diagnostics.rs
│   │       │   │   ├── edits.rs
│   │       │   │   ├── lifecycle.rs
│   │       │   │   ├── requests.rs
│   │       │   │   └── sync.rs
│   │       │   ├── render/
│   │       │   │   ├── bufferline.rs
│   │       │   │   ├── cursor.rs
│   │       │   │   ├── grid.rs
│   │       │   │   ├── statusline.rs
│   │       │   │   └── window.rs
│   │       │   └── harness/           # Headless test harness
│   │       │       ├── mod.rs
│   │       │       └── operator_motion_tests.rs
│   ├── yvim_buffer/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── buffer.rs              # Buffer struct & invariants
│   │       ├── buffer/
│   │       │   ├── access.rs          # Read accessors
│   │       │   ├── io.rs              # File load/save/reload
│   │       │   ├── meta.rs            # Metadata getters/setters
│   │       │   └── text.rs            # Text mutations
│   │       ├── io.rs
│   │       └── options.rs             # BufferOptions
│   ├── yvim_clipboard/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── lib.rs                 # Platform clipboard providers
│   ├── yvim_colors/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── ansi.rs
│   │       ├── builtin.rs
│   │       ├── color.rs
│   │       ├── error.rs
│   │       ├── highlight.rs
│   │       ├── palette.rs
│   │       └── theme.rs
│   ├── yvim_completion/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── engine.rs
│   │       ├── item.rs
│   │       └── source.rs
│   ├── yvim_config/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       ├── keymap_parser.rs
│   │       ├── loader.rs
│   │       ├── types.rs
│   │       └── value.rs
│   ├── yvim_core/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── buffer.rs
│   │       ├── buffer_id.rs
│   │       ├── diagnostic.rs
│   │       ├── error.rs
│   │       ├── event.rs
│   │       ├── layout.rs
│   │       ├── mode.rs
│   │       ├── position.rs
│   │       └── style/
│   │           ├── attributes.rs
│   │           ├── cell.rs
│   │           ├── color.rs
│   │           ├── highlight.rs
│   │           └── mod.rs
│   ├── yvim_docs/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── builtins.rs
│   │       ├── format.rs
│   │       ├── registry.rs
│   │       └── topic.rs
│   ├── yvim_event_loop/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── lib.rs
│   ├── yvim_git/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── branch.rs
│   │       ├── command.rs
│   │       ├── commit.rs
│   │       ├── diff_hunk.rs
│   │       ├── error.rs
│   │       ├── repo.rs
│   │       └── status.rs
│   ├── yvim_git_signs/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── diff.rs
│   │       ├── error.rs
│   │       ├── sign.rs
│   │       └── state.rs
│   ├── yvim_health/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── checker.rs
│   │       ├── checks.rs
│   │       └── report.rs
│   ├── yvim_io/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       ├── file.rs
│   │       ├── temp.rs
│   │       └── watcher.rs
│   ├── yvim_keymap/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       ├── parser.rs
│   │       └── types.rs
│   ├── yvim_leap/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── leap.rs
│   │       ├── search.rs
│   │       └── state.rs
│   ├── yvim_lsp/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── types.rs
│   │       ├── util.rs
│   │       └── client/
│   │           ├── client.rs
│   │           ├── connection.rs
│   │           ├── connection/
│   │           │   └── tests.rs
│   │           ├── diagnostics.rs
│   │           ├── requests.rs
│   │           ├── text_sync.rs
│   │           └── workspace.rs
│   ├── yvim_lsp_types/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── basic.rs
│   │       ├── capabilities.rs
│   │       ├── capabilities/
│   │       │   ├── general.rs
│   │       │   ├── text_document.rs
│   │       │   ├── window.rs
│   │       │   └── workspace.rs
│   │       ├── completion.rs
│   │       ├── diagnostic.rs
│   │       ├── hover.rs
│   │       ├── rpc.rs
│   │       ├── symbol.rs
│   │       └── workspace.rs
│   ├── yvim_plugin/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── config.rs
│   │       ├── error.rs
│   │       ├── event.rs
│   │       ├── manager.rs
│   │       └── plugin.rs
│   ├── yvim_process/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       ├── shell.rs
│   │       ├── manager.rs
│   │       ├── manager/
│   │       │   ├── lifecycle.rs
│   │       │   ├── query.rs
│   │       │   ├── spawn.rs
│   │       │   └── tests.rs
│   │       ├── process.rs
│   │       └── process/
│   │           ├── lifecycle.rs
│   │           ├── spawn.rs
│   │           ├── stdio.rs
│   │           └── tests.rs
│   ├── yvim_profiler/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       └── timer.rs
│   ├── yvim_project/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── detector.rs
│   │       ├── error.rs
│   │       ├── finder.rs
│   │       ├── ignore.rs
│   │       └── options.rs
│   ├── yvim_renderer/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── batch.rs
│   │       ├── cursor.rs
│   │       ├── damage.rs
│   │       └── grid.rs
│   ├── yvim_rope/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── iterators.rs
│   │       ├── node.rs
│   │       ├── node/
│   │       │   └── build.rs
│   │       ├── rope.rs
│   │       ├── rope/
│   │       │   └── edit.rs
│   │       ├── search.rs
│   │       ├── slice.rs
│   │       └── tests/
│   │           ├── basic.rs
│   │           ├── edge.rs
│   │           └── text.rs
│   ├── yvim_rpc/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── client.rs
│   │       ├── connection.rs
│   │       ├── error.rs
│   │       ├── message.rs
│   │       ├── server.rs
│   │       └── transport.rs
│   ├── yvim_session/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── buffer.rs
│   │       ├── error.rs
│   │       ├── jumplist.rs
│   │       ├── mark.rs
│   │       ├── register.rs
│   │       ├── state.rs
│   │       ├── storage.rs
│   │       └── window.rs
│   ├── yvim_snippets/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       ├── expand.rs
│   │       ├── expand/
│   │       │   └── tests.rs
│   │       ├── parser.rs
│   │       └── parser/
│   │           ├── ast.rs
│   │           ├── choice.rs
│   │           ├── escape.rs
│   │           ├── tokenize.rs
│   │           ├── tokenize/
│   │           │   └── tests.rs
│   │           ├── transform.rs
│   │           └── validation.rs
│   ├── yvim_syntax/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── builtin.rs
│   │       ├── definition.rs
│   │       ├── error.rs
│   │       ├── highlighter.rs
│   │       ├── pattern.rs
│   │       └── span.rs
│   ├── yvim_terminal/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── csi.rs
│   │       ├── events.rs
│   │       ├── events/
│   │       │   ├── csi.rs
│   │       │   ├── kitty.rs
│   │       │   ├── mouse.rs
│   │       │   ├── ss3.rs
│   │       │   └── tests/
│   │       │       ├── edge_cases.rs
│   │       │       ├── keys.rs
│   │       │       ├── modifiers.rs
│   │       │       ├── mod.rs
│   │       │       └── mouse.rs
│   │       ├── paste.rs
│   │       └── terminal.rs
│   ├── yvim_treesitter/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── cursor.rs
│   │       ├── error.rs
│   │       ├── parser.rs
│   │       ├── query.rs
│   │       └── tree.rs
│   ├── yvim_ui/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── layout.rs
│   │       ├── manager.rs
│   │       ├── tab.rs
│   │       └── window.rs
│   ├── yvim_ui_bufferline/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── bufferline.rs
│   │       ├── render.rs
│   │       ├── state.rs
│   │       └── types.rs
│   ├── yvim_ui_dashboard/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── dashboard.rs
│   │       ├── error.rs
│   │       ├── recent_file.rs
│   │       └── rendered_line.rs
│   ├── yvim_ui_menu/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       ├── menu.rs
│   │       └── menu_item.rs
│   ├── yvim_ui_notify/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs
│   │       ├── level.rs
│   │       ├── manager.rs
│   │       └── notification.rs
│   ├── yvim_ui_picker/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── builtins.rs
│   │       ├── item.rs
│   │       ├── picker.rs
│   │       └── scorer.rs
│   ├── yvim_ui_popup/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── border_style.rs
│   │       ├── error.rs
│   │       ├── popup.rs
│   │       └── rendered_line.rs
│   ├── yvim_ui_statusline/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── render.rs
│   │       ├── state.rs
│   │       ├── statusline.rs
│   │       ├── types.rs
│   │       └── winbar.rs
│   ├── yvim_ui_terminal/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── lib.rs
│   ├── yvim_ui_tree/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── entry.rs
│   │       ├── fs.rs
│   │       ├── oil.rs
│   │       └── tree.rs
│   ├── yvim_ui_which_key/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── lib.rs
│   ├── yvim_vim_engine/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── action.rs
│   │       ├── mode.rs
│   │       ├── operator.rs
│   │       ├── selection.rs
│   │       └── state.rs
│   ├── yvim_vim_ex/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── commands.rs
│   │       ├── context.rs
│   │       ├── executor.rs
│   │       ├── parser.rs
│   │       └── tests.rs
│   ├── yvim_vim_jumplist/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── entry.rs
│   │       ├── history.rs
│   │       ├── list.rs
│   │       ├── list/
│   │       │   └── tests.rs
│   │       ├── manager.rs
│   │       ├── manager/
│   │       │   └── tests.rs
│   │       └── navigation.rs
│   ├── yvim_vim_macros/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── manager.rs
│   │       └── types.rs
│   ├── yvim_vim_marks/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── global.rs
│   │       ├── local.rs
│   │       ├── manager.rs
│   │       ├── manager/
│   │       │   └── tests.rs
│   │       ├── special.rs
│   │       └── types.rs
│   ├── yvim_vim_motions/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── character.rs
│   │       ├── extra.rs
│   │       ├── find.rs
│   │       ├── line.rs
│   │       ├── paragraph.rs
│   │       ├── screen.rs
│   │       ├── search.rs
│   │       ├── text_object.rs
│   │       ├── text_object/
│   │       │   ├── bracket.rs
│   │       │   ├── line.rs
│   │       │   ├── quote.rs
│   │       │   ├── sentence.rs
│   │       │   ├── tag.rs
│   │       │   └── word.rs
│   │       ├── text_object_paragraph.rs
│   │       ├── types.rs
│   │       └── word.rs
│   ├── yvim_vim_operators/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── delete.rs
│   │       ├── modify.rs
│   │       └── types.rs
│   ├── yvim_vim_registers/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── content.rs
│   │       ├── expression.rs
│   │       ├── manager.rs
│   │       ├── manager/
│   │       │   └── tests.rs
│   │       ├── named.rs
│   │       ├── numbered.rs
│   │       ├── special.rs
│   │       └── types.rs
│   ├── yvim_vim_search/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── pattern.rs
│   │       ├── state.rs
│   │       ├── substitute.rs
│   │       └── tests.rs
│   └── yvim_vim_undo/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── node.rs
│           ├── serialize.rs
│           ├── tree.rs
│           ├── tree/
│           │   └── tests.rs
│           └── types.rs
├── docs/                              # Documentation
│   ├── API.md                         # (planned)
│   ├── CONFIGURATION.md               # (planned)
│   ├── CRATE_CHECKLIST.md             # This checklist
│   ├── FILETREE.md                    # This file tree
│   ├── IMPLEMENTATION_GUIDE.md        # Code samples & patterns
│   ├── MOTIONS.md                     # (planned)
│   ├── PLUGIN_GUIDE.md                # (planned)
│   ├── SPECS_AND_STANDARDS.md         # Vendored spec index
│   ├── TEST_MATRIX.md                 # Existing test matrix
│   └── specs/                         # Vendored authoritative specs
│       ├── jsonrpc_2.0_spec.md
│       ├── lsp_3.17_spec.md
│       ├── lsp_3.18_spec.md
│       └── xterm_ctlseqs.txt
├── examples/                          # (planned) Usage examples
│   ├── Cargo.toml
│   └── minimal_config.lua
├── scripts/                           # Build & automation scripts
│   ├── build.rs
│   ├── ci.sh                          # (planned)
│   └── fuzz.sh                        # (planned)
├── tests/                             # Integration & E2E tests
│   ├── e2e/                           # (planned)
│   ├── integration/                   # (planned)
│   └── unit/                          # (planned)
└── tools/                             # (planned) Code-generation tools
    └── generate_lsp_types.rs
```

## Notes

- `(planned)` entries are not yet present in the working tree but are required for the complete architecture.
- Each crate's `src/lib.rs` should re-export only the stable public API.
- Tests should mirror the source layout: unit tests inline, integration tests under `tests/` or `src/*/tests.rs`.
