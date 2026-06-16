# YVIM Exhaustive Crate Completion Checklist

> Last updated: 2026-06-15
>
> This document tracks the completeness and battle-readiness of every crate in the workspace.
> Legend:
> - `[x]` Implemented and tested
> - `[-]` Partial / needs hardening
> - `[ ]` Missing / stub / not started
> - `[T]` Needs more tests
>
> Each crate section ends with a **Battle-test acceptance criteria** block.

---

## Table of Contents

1. [Foundation Layer](#foundation-layer)
2. [Vim Engine Layer](#vim-engine-layer)
3. [UI Framework Layer](#ui-framework-layer)
4. [Language & Tooling Layer](#language--tooling-layer)
5. [Integration & Runtime Layer](#integration--runtime-layer)
6. [Cross-Cutting Concerns](#cross-cutting-concerns)

---

## Foundation Layer

### `yvim_core`

- [x] ID newtypes (`BufferId`, `WindowId`, `TabpageId`, `ServerId`, `ProcessId`, `TimerId`, `RequestId`)
- [x] Buffer metadata enums (`FileFormat`, `Encoding`, `BufferType`, `SignColumnMode`, `ConcealCursorMode`)
- [x] Diagnostic / LSP / completion shared enums
- [x] `YvimError` with `thiserror`
- [x] Input events (`KeyCode`, `KeyModifiers`, `KeyEvent`, `MouseEvent`)
- [x] Layout / geometry primitives (`Rect`, `Anchor`, `BorderStyle`, `BorderChars`, `ScrollDirection`, `SplitDirection`, `WindowRelative`)
- [x] Vim modes (`Mode`, `VisualMode`, `SelectMode`)
- [x] Position / range primitives (`Position`, `Range`)
- [x] Style primitives (`Color`, `CellAttributes`, `Cell`, `HighlightGroup`)
- [x] Serialize/deserialize round-trips for all public types (`crates/yvim_core/src/tests.rs`)
- [x] Property-based tests for `CellAttributes` combinations (serde round-trip, union/intersection/complement identities)

**Battle-test acceptance criteria**
- [x] Serde round-trip tests for every exported enum, struct, newtype ID, color, cell, and workspace edit
- [x] Property-based tests verify `CellAttributes` bitflag semantics and serde round-trips
- [ ] 100% public type coverage in doc tests
- [ ] `Color` parsing exhaustive (ANSI 0-255, RGB hex, named colors, invalid inputs)

---

### `yvim_rope`

- [x] Immutable rope with `Arc<Node>` B-tree
- [x] Insert / delete / replace / concat / split
- [x] Node merge/split heuristics
- [x] Iterators (`ChunksIter`, `CharsIter`, `BytesIter`, `LinesIter`)
- [x] `RopeSlice` borrowed view with sub-slicing
- [x] Line/char conversions, display width, grapheme count
- [x] Property-based quickcheck tests vs plain `String`
- [x] Deterministic randomized stress tests
- [x] Criterion benchmarks
- [-] Efficient search (currently converts to `String`)
- [ ] Regex search over rope
- [ ] Transactional multi-edit API
- [ ] Memory-mapped loading for huge files
- [ ] SIMD-accelerated search
- [T] More fuzz tests for arbitrary edit sequences

**Battle-test acceptance criteria**
- [x] All public methods have unit tests
- [x] Unicode edge cases covered (ZWJ, combining marks, BOM)
- [x] Empty rope, single-leaf, deeply-nested tree invariants tested
- [x] Randomized edit sequence property tests pass
- [ ] Invalid UTF-8 handling strategy documented
- [ ] Large-file (>100MB) benchmark

---

### `yvim_buffer`

- [x] `Buffer` wrapping rope with id/path/name/dirty flag
- [x] Read accessors, text editing, file I/O
- [x] Metadata getters/setters, dirty tracking
- [x] `BufferOptions`, `FileFormat`
- [x] Comprehensive tests for all public methods and edge cases
- [x] File I/O error path tests
- [-] Buffer is simpler than architecture spec
- [ ] Integrate undo tree (`yvim_vim_undo`)
- [ ] Integrate marks (`yvim_vim_marks`)
- [ ] Diagnostics, extmarks, sign placements, virtual text
- [ ] `changed_tick`, `buftype`, `swapfile`
- [ ] Language id / tree-sitter tree hook
- [ ] Concurrent access design (`Arc<RwLock<Rope>>`)
- [ ] Encoding detection beyond UTF-8
- [T] Large file (>100MB) handling tests

**Battle-test acceptance criteria**
- [x] Buffer invariants hold after every public mutation
- [x] Dirty flag flips correctly on edit/save/reload
- [x] Line-ending normalization preserves semantics
- [ ] Undo/redo integration produces correct text state

---

### `yvim_terminal`

- [x] `Terminal` struct opening `/dev/tty`, raw mode via `libc`
- [x] Buffered output, non-blocking read
- [x] Output helpers (cursor, clear, colors, attributes, alt screen, mouse, paste, focus, title, scroll, bell)
- [x] CSI parameter parsing
- [x] Bracketed paste state machine
- [x] Input parsing: ANSI/CSI/SS3/Kitty keyboard/SGR mouse/focus/paste
- [-] Unix-only; Windows implementation missing
- [ ] `ColorSupport` detection
- [ ] Terminfo database integration
- [ ] Query terminal capabilities (DA, DA2, color)
- [ ] OSC 52 clipboard integration
- [x] Input parser edge-case and property tests
- [x] Escape-sequence round-trip tests

**Battle-test acceptance criteria**
- [ ] All supported input bytes parse without panic
- [ ] Output sequences match xterm behavior for supported features
- [ ] Terminal state restored on drop even on panic
- [ ] Mouse reporting modes generate correct events

---

### `yvim_renderer`

- [x] Double-buffered `Grid` with `get`/`set`, `put_str`, `clear`
- [x] `DamageTracker` per-row
- [x] `RenderBatch` escape-sequence builder
- [x] `render_grid_diff` top-level function
- [x] Wide-character / combining-character cell handling using `unicode_width`
- [x] Comprehensive tests for Grid, DamageTracker, RenderBatch, render_grid_diff
- [x] Dead dependencies removed
- [ ] Scroll-region optimization
- [ ] Integration with actual terminal flush
- [ ] Theme color resolution
- [x] Diff correctness property tests

**Battle-test acceptance criteria**
- [x] Grid diff produces minimal escape-sequence output
- [x] Damage tracking invalidates exactly changed rows/columns
- [x] Unicode width correctness for all rendered cells
- [x] Resize preserves content correctly
- [ ] Scroll-region optimization reduces output on scroll

---

### `yvim_event_loop`

- [x] `EventLoop` crossbeam-channel based
- [x] Event enum covering keys, mouse, paste, focus, resize, signals, timers, LSP, process I/O, user
- [x] Timer heap (one-shot/interval), lazy cancellation
- [x] `RedrawHandle`, `EventInjector`
- [x] Dead `tokio` dependency removed
- [ ] Signal handling integration (`libc`)
- [ ] Dedicated input-reading thread
- [ ] Timer drift correction / frame pacing
- [ ] Idle event scheduling
- [x] Timer ordering and edge-case tests
- [x] Redraw pacing tests

**Battle-test acceptance criteria**
- [ ] Events dispatched in order
- [ ] Timer deadlines honored within 1ms at normal load
- [ ] Loop shuts down cleanly under all event types
- [ ] No busy-waiting when idle

---

## Vim Engine Layer

### `yvim_vim_engine`

- [x] `VimState` with modes, operator-pending, count, register, key buffer
- [x] Visual selection normalization
- [x] `VimAction` enum
- [x] Key-input interpreter / dispatcher (`process_key`)
- [x] Operator + motion composition engine
- [x] Mode transition correctness
- [x] Dot-repeat (`.`) records and replays last change as key sequence
- [-] Macro playback dispatch (`@`) returns action; caller feeds register keys
- [x] State machine property tests
- [x] Action replay tests

**Battle-test acceptance criteria**
- [x] Every mode transition documented and tested
- [x] Operator-pending resolves every supported motion/text-object
- [x] Count and register prefixes compose correctly
- [x] State remains valid after arbitrary key sequences (cancel/reset paths tested)
- [x] Dot-repeat replays last change
- [ ] Macro playback dispatches correctly

---

### `yvim_vim_motions`

- [x] Character motions (`h/j/k/l`, arrows)
- [x] Word motions (`w/W/e/E/b/B/ge/gE`)
- [x] Line motions (`0/^/$/g_`, `+/-/_`)
- [x] Screen motions (`gg/G/H/M/L/%`)
- [x] Find motions (`f/F/t/T`)
- [x] Paragraph/sentence motions
- [x] Text objects (`iw/aw`, `iW/aW`, `is/as`, `ip/ap`, quotes, brackets, `it/at`)
- [x] Mark-based motions (`'a`, `` `a ``, special marks)
- [-] `gj/gk/g0/g^/g$/gm` assume no wrapping
- [ ] Screen-line wrapping-aware motions
- [T] Property tests comparing motion results to reference implementation

**Battle-test acceptance criteria**
- [x] Every motion from `:help motion.txt` implemented or explicitly out-of-scope
- [x] Count prefixes multiply correctly
- [x] Empty/single-line buffer edge cases handled
- [ ] Multibyte column arithmetic correct (grapheme-aware)

---

### `yvim_vim_operators`

- [x] `op_delete`, `op_change`, `op_yank`
- [x] `op_shift_right/left`, `op_indent`
- [x] `op_upper/lower/swap_case`
- [x] `op_join`
- [x] `op_format`
- [x] `op_filter` (error stub with clear message)
- [x] `op_fold`, `op_fold_open`, `op_fold_close` (text-preserving stubs)
- [x] Surround operators (`op_add_surround`, `op_delete_surround`, `op_change_surround`)
- [-] Integration with registers/undo (done in `yvim_bin` caller)
- [ ] Auto-indent heuristics improved
- [x] Operator + motion combinations tested exhaustively

**Battle-test acceptance criteria**
- [x] Each operator works with charwise/linewise/blockwise selections
- [x] Cursor lands at Vim-specified position after operation
- [x] Yanked/deleted text matches register semantics
- [ ] Repeated operator behaves idempotently where expected

---

### `yvim_vim_registers`

- [x] Unnamed `"`
- [x] Numbered `0-9`
- [x] Named `a-z` + uppercase append
- [x] Small-delete `-`
- [x] Black hole `_`
- [x] Special `:./%#=/+*`
- [x] Register content types (charwise/linewise/blockwise)
- [x] Yank/delete rotation semantics
- [x] Clipboard registers (`*`, `+`) sync with OS clipboard provider
- [x] OS clipboard integration via `yvim_clipboard`
- [ ] Expression register full Vimscript
- [ ] Read-only enforcement for `:./%#`
- [x] Append semantics edge cases
- [x] Numbered register rotation property tests

**Battle-test acceptance criteria**
- [x] Register contents match Vim semantics for every register class
- [x] Appending to named registers preserves type
- [x] Numbered registers rotate on delete (not yank)
- [x] Clipboard registers sync with OS when available

---

### `yvim_vim_marks`

- [x] Local marks `a-z`
- [x] Global marks `A-Z`
- [x] Special auto-marks `^ . < > [ ] ( ) { } `` `
- [x] Per-buffer mark sets
- [x] Mark insertion/deletion
- [x] Line/col shift on edit
- [x] `MarkProvider` trait
- [x] `` `` `` last-jump mark support
- [ ] Column shifts use grapheme columns
- [ ] Persistence (session / file)
- [x] Shift-after-edit correctness
- [x] Global mark buffer cleanup

**Battle-test acceptance criteria**
- [x] Setting/getting/removing marks round-trips
- [x] Marks shift correctly after insert/delete before/after mark
- [x] Global marks survive buffer deletion until explicitly cleared
- [x] Special marks (`[`, `]`, `<`, `>`) updated by operations
- [ ] Column shifts grapheme-aware

---

### `yvim_vim_jumplist`

- [x] Per-window jump stack
- [x] Backward/forward (`C-o`/`C-i`)
- [x] Deduplication, capacity limit, rewind semantics
- [x] Buffer removal adjustment
- [x] Line shifting
- [ ] Trigger integration with motions
- [ ] Cross-window jump synchronization
- [x] Stress tests for capacity/dedup (unit + quickcheck property tests)
- [ ] Concurrent mutation tests (not yet implemented)

**Battle-test acceptance criteria**
- [x] Jump navigation never panics at stack boundaries
- [x] Deduplication preserves recency order
- [x] Buffer removal correctly adjusts indices
- [x] Long jump sequences replay deterministically

---

### `yvim_vim_undo`

- [x] Undo tree with branching history
- [x] `u`/`C-r`, `g-`/`g+`, `undo_all`/`redo_all`
- [x] `goto` by node id
- [x] Save-point marking
- [x] Pruning unrelated branches
- [x] Persistent undo serialization (serde_json)
- [ ] Timestamp-based undo (`:earlier`/`:later`)
- [ ] Time-based pruning
- [ ] Integration with rope/buffer edit model
- [x] Property tests: random sequences of edits/undos/redos
- [x] Persistent undo error-path tests

**Battle-test acceptance criteria**
- [x] Every undo/redo produces the exact expected text
- [x] Branching history preserves all reachable states
- [x] Serialization round-trip preserves tree structure
- [ ] Concurrent edits (if supported) maintain consistency

---

### `yvim_vim_search`

- [x] `SearchState` with pattern caching
- [x] Forward/backward search with wrapscan
- [x] `n`/`N` navigation
- [x] Search history, smartcase/ignorecase, whole-word
- [x] `*`/`#`/g*/g# helpers
- [x] Substitute parsing (`:s///` flags)
- [-] Search operates on single `&str`, not rope/buffer
- [ ] Multi-line regex search
- [ ] Incsearch highlighting applied to buffer
- [-] Substitute line-range/count/confirm loop (range supported in yvim_vim_ex)
- [x] Regex-vs-literal exhaustive cases
- [x] Wrapscan boundary cases

**Battle-test acceptance criteria**
- [x] Search results match Vim/regex semantics
- [x] Smartcase correctly toggles case sensitivity
- [x] Wrapscan option honored
- [x] Substitute flags (`g`, `c`, `i`, `I`) implemented

---

### `yvim_vim_macros`

- [x] Recording to named registers `a-zA-Z0-9`
- [x] Playback returning key sequence
- [x] `@@` last-played
- [x] Playback-state flag
- [x] Recursive macro guard (`playback_stack`) and max recursion depth
- [-] Integration with input dispatcher (`@` dispatches action; caller feeds keys)
- [x] Recording/playback equivalence tests
- [x] Invalid register handling

**Battle-test acceptance criteria**
- [x] Recorded keystrokes replay identically
- [x] Recursive macros are bounded
- [x] Playback state prevents double-recording
- [ ] Macro registers persist like other registers

---

### `yvim_vim_ex`

- [x] Parser for `:w`, `:wq`, `:q`, `:e`, `:sp/:vs`, `:bd`, `:bn/:bp`
- [x] `:set`, `:number/:relativenumber`, `:buffers/:ls`
- [x] `:marks`, `:jumps`, `:registers`, `:pwd`, `:undolist`, `:cd`, `:noh`
- [x] Range parsing (`:1,5d`, `:%d`, `:.,$d`)
- [x] `:delete` execution over ranges
- [x] `:substitute` execution using `yvim_vim_search`
- [x] Testable `ExUi` abstraction + executor tests
- [x] `CommandHistory` module with up/down recall and prefix search
- [-] History integration into command-line input loop
- [ ] Expression evaluation (`:echo`, `:let`)
- [x] Parser coverage for all common Ex commands

**Battle-test acceptance criteria**
- [x] Every parsed command has a test
- [x] Range parsing matches Vim semantics
- [x] Executor is unit-testable without a real terminal
- [ ] Error messages are helpful

---

## UI Framework Layer

### `yvim_ui`

- [x] `UIManager`, `Tabpage`, `Window`, `ViewState`, `CursorPosition`
- [x] `LayoutNode`, binary splits, floats
- [ ] Multi-way splits
- [ ] Integration with renderer and buffer manager
- [ ] Event handling for window commands (`C-w` family)
- [ ] Window resize/reflow correctness
- [ ] Floating window z-index and clipping
- [x] Layout tree property tests
- [x] Resize invariants

**Battle-test acceptance criteria**
- [x] Layout tree remains valid after any sequence of splits/closes
- [x] Window coordinates never overlap incorrectly
- [x] Resize preserves ratios within rounding error
- [x] Current window tracking is consistent

---

### `yvim_ui_bufferline`

- [x] `Bufferline` state, `BufferTab`, sorting, pin/unpin
- [x] Pick mode, diagnostics counts, visible tab windowing
- [x] Unicode-aware truncation and icons
- [x] `render_to_grid` draws tabs to `yvim_renderer::Grid`
- [x] Active/inactive color backgrounds, modified indicator, close icon
- [x] Width-constrained rendering clips overflow
- [ ] Live link to editor buffer list
- [ ] Mouse click handling
- [ ] Separator styles drawn between tabs
- [x] Sorting/pinning behavior tests
- [x] Width-constrained rendering tests
- [x] Grid rendering tests

**Battle-test acceptance criteria**
- [x] Tabs render correctly within width
- [x] Pinning preserves order across sorts
- [x] Pick-mode letters unique and stable
- [x] Modified/diagnostic indicators rendered
- [ ] Live link updates when buffers change

---

### `yvim_ui_statusline`

- [x] `Statusline` state and segment builder
- [x] Mode/git/diagnostics/position/macro/search segments
- [x] `Winbar` breadcrumbs
- [x] `Statusline::render_to_grid` draws to `yvim_renderer::Grid`
- [x] Theme color mapping via `StatuslineColor::to_renderer_color`
- [x] Width-constrained rendering with right-side and path truncation
- [ ] Clickable segments
- [ ] Global statusline mode
- [x] Segment overflow handling
- [x] Mode color mapping

**Battle-test acceptance criteria**
- [x] Statusline renders within exact width
- [x] Segments truncated gracefully when too long
- [x] Mode color matches theme
- [ ] Inactive windows dimmed

---

### `yvim_ui_notify`

- [x] `NotifyManager`, `Notification`, `NotifyLevel`
- [x] Show/dismiss, auto-timeout, prune expired
- [x] `render_to_grid` draws notifications with level colors and bounds limits
- [-] Stacking and animations (framework supports downward LIFO stack)
- [ ] Notification history browser
- [x] Timeout/expiration tests
- [x] Concurrent add/dismiss

**Battle-test acceptance criteria**
- [x] Notifications never overflow screen bounds
- [x] Level-based timeouts honored
- [x] Stacking order is LIFO (newest first) by default
- [ ] History persists across session

---

### `yvim_ui_popup`

- [x] `Popup`, `PopupPosition`, `PopupSize`, `BorderStyle`
- [x] Border drawing (single/double/rounded/none)
- [x] Content padding/truncation
- [x] Scrollable content with line/page/home/end navigation
- [x] Key handling (Esc/q close, j/k/up/down, C-d/C-u/page, g/G/home/end)
- [x] `render_to_grid` integration with `yvim_renderer::Grid`
- [x] Optional one-cell shadow drawn offset down/right
- [x] Absolute, centered-in-parent, and cursor-relative positioning helpers
- [x] Optional title rendered inside the top border
- [-] No z-index, transparency, or multiple-popup stacking
- [ ] Position relative to window (ratio-based)
- [ ] Multiple popups z-ordered correctly
- [x] Border rendering tests
- [x] Size constraint tests
- [x] Scroll/key handling tests
- [x] Grid rendering tests

**Battle-test acceptance criteria**
- [x] Popup renders within declared width/height
- [x] Borders render correctly for all styles
- [x] Content truncated to fit inner area
- [x] Scroll offset stays within bounds
- [x] Shadow clips to grid bounds
- [ ] Multiple popups z-ordered correctly

---

### `yvim_ui_menu`

- [x] `Menu`, `MenuItem`, `ItemAction`, `ActionId`
- [x] Next/prev selection, submenus, render to strings
- [x] `handle_key` dispatch with `KeyEvent` (arrows, tab, enter, esc, shortcuts)
- [x] `render_to_grid` integration with `yvim_renderer::Grid`
- [x] Height-constrained rendering with auto-scroll to selected item
- [x] Selected-row highlight with customizable colors
- [x] Submenu open/close/cancel restores parent selection
- [x] Selection wrapping
- [ ] Actual overlay widget z-index
- [ ] Mouse click handling
- [x] Selection wrapping tests
- [x] Submenu lifecycle tests
- [x] Scroll/height tests

**Battle-test acceptance criteria**
- [x] Menu selection cycles correctly
- [x] Submenu opens/closes without losing parent state
- [x] Action IDs map uniquely
- [x] Rendering respects width
- [x] Rendering respects height and scrolls overflow

---

### `yvim_ui_tree`

- [x] `FileTree`, `TreeEntry`, `EntryType`
- [x] Directory traversal, expand/collapse, navigation
- [x] FS ops: create/delete/rename
- [x] Oil-style buffer editing mode
- [x] `render_to_grid` draws tree lines with indentation, icons, and selection highlight
- [x] Auto-scrolls to keep selected entry visible
- [x] Git status character indicators rendered when `git_status` is set
- [-] Git status always `None` in the default implementation
- [ ] Async directory loading
- [ ] Filesystem watcher integration
- [ ] Bulk rename validation
- [x] FS operation tests with temp dirs
- [x] Oil change application tests
- [x] Grid rendering tests

**Battle-test acceptance criteria**
- [x] Tree reflects filesystem after any operation
- [x] Selected row remains visible when scrolling
- [ ] Oil changes apply atomically or roll back on error
- [ ] Git status indicators accurate when enabled
- [ ] Large directories load without blocking

---

### `yvim_ui_picker`

- [x] `Picker`, `PickerItem`, `PickerLayout`
- [x] `Scorer` trait + `FzfScorer`
- [x] Filtering, navigation, selection, preview text
- [x] Built-ins: find_files, buffers, git_files, oldfiles
- [x] `render_to_grid` draws query, items, and selected row
- [-] Async item loading
- [-] Syntax-highlighted preview
- [ ] Multi-select send to qflist
- [x] Layout strategies enum (horizontal, vertical, center, ivy)
- [T] Fzf scoring equivalence tests
- [T] Large list performance

**Battle-test acceptance criteria**
- [x] Scoring matches fzf algorithm closely
- [ ] Filtering updates in <16ms for 10k items
- [ ] Multi-select actions fire correctly
- [ ] Preview scrolls independently

---

### `yvim_ui_which_key`

- [x] `WhichKey`, nested key maps, visibility state
- [x] Render popup from keymap tree (`WhichKeyLayout::render_which_key` / `render_to_grid`)
- [x] Integration with `yvim_keymap` (`WhichKey::from_keymap_tree`)
- [x] Timeout-based display wired in main event loop
- [x] Nested prefix tests
- [x] Group label tests

**Battle-test acceptance criteria**
- [x] Popup shows all children of current prefix
- [x] Group labels render
- [x] Unknown prefix handled gracefully
- [-] Timeout shows/hides popup (show wired; auto-hide on idle not yet implemented)

---

### `yvim_ui_dashboard`

- [x] `Dashboard`, `RecentFile`, `RenderedLine`
- [x] Header/footer, recent files, shortcuts, height fitting
- [x] Recent files persistence (`load_recent_files` / `save_recent_files`)
- [x] Recent file deduplication, ordering, and limit enforcement
- [x] Interactive shortcut handling (action IDs stored; dispatch lives in `yvim_bin`)
- [x] Startup flow integration
- [x] Rendering at various terminal sizes
- [x] Recent file limit/deduplication

**Battle-test acceptance criteria**
- [x] Dashboard centers content correctly
- [ ] Shortcuts invoke configured actions
- [x] Recent files list bounded and deduplicated
- [x] Resizes gracefully

---

### `yvim_ui_terminal`

- [x] `Terminal`, `TerminalManager`, `TermMode`
- [x] Scrollback buffer, visible lines, scroll up/down
- [x] VT parser state machine (`VtParser`)
- [x] Screen grid with cursor, styles, colors
- [x] SGR attributes (bold, italic, ANSI/256/truecolor)
- [x] Cursor movement, clear screen/line
- [x] Alternate screen, bracketed paste awareness
- [x] `TerminalEmulator` wrapping real/mock process
- [x] `send_input` forwards bytes to process
- [x] Key-event → PTY bytes encoder (`input::encode_key_event`)
- [x] Scroll regions, insert/delete lines, reverse index, save/restore cursor
- [x] 128 unit tests
- [x] Full Unix PTY support via `yvim_process::pty::Pty`
- [ ] Windows PTY backend
- [ ] Full VT emulation completeness (sixel, DCS, etc.)
- [x] Scrollback tests
- [x] VT sequence tests
- [x] Input encoder tests

**Battle-test acceptance criteria**
- [x] Common VT sequences parse and update screen state
- [x] Scrollback preserves history
- [x] Escape to normal mode works (`C-\ C-n`)
- [x] Process I/O does not block UI

---

## Language & Tooling Layer

### `yvim_lsp`

- [x] `LspClient` lifecycle, initialize, shutdown
- [x] Request wrappers (hover, definition, references, completion, formatting, rename, code actions, signature help, workspace symbol)
- [x] Text-sync notifications
- [x] Diagnostic/notification parsing
- [x] Workspace edit application (`WorkspaceEditApplier`)
- [x] Progress reporting (`ProgressTracker`)
- [x] Code lens / inlay hint helpers
- [-] No multi-server/workspace-folder management
- [ ] Semantic token helpers
- [x] Mock server integration tests
- [x] Capability negotiation tests

**Battle-test acceptance criteria**
- [x] Full initialize handshake tested against mock server
- [x] Every request method has a round-trip test
- [x] Text sync matches server capability
- [ ] Server crash handled gracefully

---

### `yvim_lsp_types`

- [x] JSON-RPC base types
- [x] Capabilities (general, window, workspace, text document)
- [x] Completion, diagnostic, hover, symbol, workspace types
- [x] Serde round-trips
- [x] Change annotations, annotated text edits
- [-] Intentional subset; many types omitted
- [ ] Complete 3.18 type coverage
- [ ] Meta-model generation scripts
- [x] Type serialization tests

**Battle-test acceptance criteria**
- [x] Every type round-trips through serde_json
- [x] Unknown enum values handled gracefully
- [x] Capability builders produce valid JSON
- [ ] 3.17/3.18 spec compliance verified

---

### `yvim_completion`

- [x] `CompletionEngine` aggregator
- [x] Buffer word completion
- [x] Path completion
- [x] `LspCompletionSource` with snippet expansion
- [x] Bonus-based ranking (exact/prefix/substring/fuzzy)
- [ ] Ghost text
- [ ] Command-line completion
- [x] Source deduplication tests
- [x] Ranking correctness

**Battle-test acceptance criteria**
- [x] Buffer words from all buffers
- [x] Path completion works in command line and insert
- [x] LSP source integrates with snippets
- [ ] Menu updates on every keystroke

---

### `yvim_snippets`

- [x] Tokenizer/parser for tab stops, placeholders, choices, variables, transforms
- [x] Expansion engine
- [x] Validation and escape handling
- [-] No integration with completion insertion
- [ ] Variable resolver defaults (TM_*)
- [ ] Nested placeholder navigation
- [ ] Integration with completion engine
- [x] Parser edge cases
- [x] Expansion equivalence to VSCode snippets

**Battle-test acceptance criteria**
- [x] VSCode snippet samples expand correctly
- [x] Tab stop navigation order correct
- [ ] Placeholder linked edits sync
- [x] Invalid snippet syntax errors are helpful

---

### `yvim_syntax`

- [x] Regex-based highlighter
- [x] Incremental re-highlighting
- [x] Built-ins for Rust, Python, JS, Markdown, TOML, YAML
- [x] Region-based multiline rules (strings, comments, block comments)
- [ ] Tree-sitter fallback integration
- [x] More language definitions (Go, C, C++, Java, TypeScript, JSON, HTML, CSS, SQL, Bash, Lua)
- [ ] Conceal support
- [T] Highlighter output correctness
- [T] Incremental highlight update

**Battle-test acceptance criteria**
- [x] Highlight spans cover all tokens
- [x] Incremental updates match full re-highlight
- [x] Multiline regions handled correctly
- [ ] Performance acceptable on large files

---

### `yvim_treesitter`

- [x] Mock API (`SyntaxTree`, `Node`, `TreeCursor`, `HighlightQuery`)
- [x] Language detection from path
- [-] No real tree-sitter dependency/grammars
- [ ] Real tree-sitter dependency/grammars
- [ ] Parser installation/management
- [ ] Query execution
- [ ] Incremental parsing
- [x] Mock grammar/query tests

**Battle-test acceptance criteria**
- [ ] Real parsers produce correct syntax trees
- [ ] Highlight queries match nvim-treesitter
- [ ] Incremental edits update tree correctly
- [ ] Missing parser graceful fallback

---

### `yvim_git`

- [x] Repo discovery, status, branch, log, blame, diff
- [x] Async `run_git` helper
- [x] Stash management (push/pop/apply/drop/keep-index)
- [x] Branch create/delete/checkout/merge (fast-forward and with message)
- [x] Remote add/remove/fetch/push/pull
- [ ] Rebase helper
- [ ] Worktree support
- [x] Parser tests for all git outputs
- [x] Integration tests with real repos

**Battle-test acceptance criteria**
- [x] All git parsers handle real CLI output
- [x] Async commands cancel cleanly
- [x] Missing git binary handled gracefully
- [ ] Large diffs processed efficiently

---

### `yvim_git_signs`

- [x] Convert `DiffHunk`/`Status` to `GitSign`
- [x] Per-buffer state cache
- [-] `ChangeDelete` sign type declared but unused
- [ ] Integration with buffer sign column
- [ ] Hunk navigation (`]c`/`[c`)
- [ ] Stage/reset hunk actions
- [x] Sign placement correctness
- [x] State cache invalidation

**Battle-test acceptance criteria**
- [ ] Signs placed on correct lines
- [ ] Cache invalidated on buffer edit
- [ ] Hunk navigation jumps to next change
- [ ] Stage/reset update git index

---

## Integration & Runtime Layer

### `yvim_session`

- [x] Serializable session state
- [x] Atomic save/load/list/delete
- [x] Version validation
- [x] Full editor state snapshot/restore via `SessionManager`
- [x] Buffer text content round-trip
- [x] Window/tab layout round-trip
- [x] Jumps, marks, registers round-trip
- [x] Auto-save/auto-restore helpers
- [x] Multiple sessions, partial restore tests
- [x] End-to-end editor session test

**Battle-test acceptance criteria**
- [x] Session restores buffers, windows, tabs, jumps, marks
- [x] Atomic save does not corrupt existing session
- [x] Old session versions migrate or error cleanly
- [x] Multiple sessions managed without collision

---

### `yvim_project`

- [x] Root detection by markers
- [x] File finding
- [x] `Project` helper
- [x] Full gitignore parser (anchored, negation, globstar, char classes, directory-only)
- [x] `Gitignore` / `IgnoreSet` API
- [x] Comprehensive gitignore tests
- [ ] Project switch UI integration
- [ ] Per-project settings (`.nvim.lua`)
- [x] Root detection tests

**Battle-test acceptance criteria**
- [x] Root detection finds correct project root
- [x] Ignore rules skip build artifacts
- [ ] Project switching preserves session
- [ ] Local config loaded safely sandboxed

---

### `yvim_keymap`

- [x] `KeymapTree`, `KeymapNode`, sequence parsing (`<C-x>`, `<leader>`, `<Space>`)
- [x] Map/unmap/list/prefix checks
- [x] Comprehensive special-key parsing (modifiers, arrows, F-keys, mouse, special keys)
- [x] `KeymapResolver` with prefix resolution
- [x] Timeout handling
- [x] `nowait` semantics
- [x] `silent`/`noremap` storage
- [ ] Buffer-local keymaps
- [ ] Expr keymaps
- [x] Sequence parsing exhaustive
- [x] Prefix resolution

**Battle-test acceptance criteria**
- [x] All Vim key notation forms parse
- [x] Prefix resolution returns correct action or pending state
- [x] Timeout emits original keys as typed
- [ ] Buffer-local overrides global maps

---

### `yvim_config`

- [x] Config structs (`EditorOptions`, `KeymapConfig`, `PluginConfig`, `LspServerConfig`)
- [x] `Config::from_lua` line parser for `vim.opt`, `vim.keymap.set`, `vim.g`
- [-] Not a real Lua runtime
- [ ] Full Lua 5.1/LuaJIT runtime via `mlua`
- [ ] Plugin loading execution
- [ ] LSP config execution
- [x] Parser tests
- [x] Config merge/override

**Battle-test acceptance criteria**
- [x] Common user configs parse without error
- [ ] Nested Lua tables supported
- [x] Errors report file/line
- [ ] Config reload updates runtime state

---

### `yvim_api`

- [x] `YvimApi` facade stub
- [x] JSON-RPC request/response types
- [-] Not wired to real `Editor`
- [ ] Full nvim-compatible API surface
- [ ] Real editor integration
- [ ] MsgPack-RPC support
- [x] RPC handler tests
- [x] API method tests

**Battle-test acceptance criteria**
- [ ] All exposed API methods affect real editor state
- [ ] RPC serialization round-trips
- [ ] Invalid requests return proper errors
- [ ] API stable across versions

---

### `yvim_rpc`

- [x] `RpcClient`, `RpcServer`, `ConnectionManager`, `FramedTransport`
- [x] Content-Length framing
- [x] Request/response matching, notifications, reconnect, health checks
- [ ] MsgPack transport
- [ ] UI protocol external GUI support
- [x] Connection failure tests
- [x] Notification ordering tests

**Battle-test acceptance criteria**
- [x] JSON-RPC framing parsed correctly
- [x] Out-of-order responses matched by id
- [x] Reconnect recovers state
- [x] Health check reports accurately

---

### `yvim_plugin`

- [x] `Plugin` trait, `PluginManager`, `PluginConfig`, `PluginEvent`
- [x] JSON/TOML manifest loading
- [-] Only `StubPlugin` exists
- [ ] Lua plugin runtime
- [ ] Rust native plugin loading
- [ ] Remote RPC plugins
- [x] Manifest parsing
- [x] Plugin lifecycle

**Battle-test acceptance criteria**
- [ ] Plugins load from configured directories
- [ ] Lua plugins execute in sandbox
- [ ] Native plugins link safely
- [ ] Plugin errors do not crash editor

---

### `yvim_io`

- [x] Async read/write file
- [x] Atomic `TempFile`
- [x] Polling-based `FileWatcher`
- [x] `notify`-based watcher backend (feature `notify-watcher`)
- [x] `WatcherBackend` trait + auto-selection
- [x] Debouncing and recursive directory watching
- [x] Tests for both backends
- [x] File I/O error paths
- [x] Watcher event debouncing

**Battle-test acceptance criteria**
- [x] Async file operations complete without blocking
- [x] Temp file atomic rename on commit
- [x] Watcher detects create/modify/delete
- [x] Debouncing prevents event storms

---

### `yvim_process`

- [x] `Process` wrapper with stdio channels
- [x] `ProcessManager` spawn/kill/terminate/wait/reap
- [x] Shell helpers with timeout
- [x] Raw byte stdin support for terminal integration
- [x] Flaky async stdout/stderr tests hardened with polling loops
- [x] Manager zombie reaping tested with timeout polling
- [x] Unix PTY support (`posix_openpt` + fork + execvp + `TIOCSWINSZ`)
- [x] Windows PTY backend (ConPTY via `CreatePseudoConsole`; cross-compiles for `x86_64-pc-windows-msvc`; runtime test pending on Windows hardware)
- [ ] Job control (background/foreground)
- [x] Process lifecycle tests
- [x] Timeout behavior
- [x] PTY spawn/resize/kill tests

**Battle-test acceptance criteria**
- [x] Spawned processes produce expected output
- [x] Timeout kills hanging process
- [x] Stdout/stderr streams not lost
- [x] Reaper cleans up zombie processes

---

### `yvim_clipboard`

- [x] Provider pattern (`ClipboardProvider` trait)
- [x] macOS `pbcopy`/`pbpaste` provider
- [x] Linux Wayland (`wl-copy`/`wl-paste`) provider
- [x] Linux X11 (`xclip`) provider
- [x] Windows PowerShell provider
- [x] Noop fallback provider
- [x] Runtime auto-detection
- [x] Provider mock tests
- [T] Real round-trip tests on each platform

**Battle-test acceptance criteria**
- [x] Copy/paste round-trip works on all supported platforms (provider logic)
- [x] Falls back gracefully when no provider available
- [x] Large clipboard contents handled
- [x] Concurrent access safe (tests serialized)

---

### `yvim_colors`

- [x] `Color`, `Palette`, `Theme`, `HighlightGroup`, `HighlightStyle`
- [x] Default dark/light themes
- [x] Theme loading from TOML/JSON files
- [x] Neovim/vim highlight group alias mapping
- [x] Serializable theme schema
- [x] Tests for parsing, loading, missing files, invalid colors
- [x] Theme application tests

**Battle-test acceptance criteria**
- [x] All named highlight groups resolve
- [x] RGB/ANSI conversions exact
- [x] 256-color fallback visually close
- [ ] Theme reload updates UI

---

### `yvim_health`

- [x] `HealthChecker`, `HealthReport`, `HealthCheck`, `Severity`
- [x] Registry pattern for per-crate/check registration
- [x] Checks for Rust toolchain, git, clipboard, LSP servers, terminal, tree-sitter parsers, file watcher
- [x] `:checkhealth`-style formatted report
- [x] Tests for checks and formatter
- [x] End-to-end `:checkhealth` test against real environment

**Battle-test acceptance criteria**
- [x] All health checks run without panic
- [x] Missing dependencies reported clearly
- [x] Reports grouped by crate
- [x] Output matches `:checkhealth` style

---

### `yvim_docs`

- [x] `HelpRegistry`, `HelpTopic`, markdown-like renderer
- [x] Built-in motion/operator/command/option/mode topics
- [x] `:help <topic>` command parser/executor
- [x] Topic prefix and fuzzy search
- [x] `HelpRenderer` for terminal lines with highlighting
- [x] User help file loading from `~/.config/yvim/doc/` and `./doc/`
- [x] Tests for command parsing, lookup, rendering, user file loading
- [ ] `:help` command integration in main editor
- [T] Tag jump support

**Battle-test acceptance criteria**
- [x] `:help <topic>` finds built-in topics
- [x] Markdown renders to terminal lines
- [ ] Tag jumps navigate within help
- [x] User help files load from config path

---

### `yvim_profiler`

- [x] `Profiler` with named timers, `TimerStats`
- [x] Report generation
- [x] Flame graph folded-stack output
- [x] `Profiler::span` closure helper
- [x] `MemoryProfiler` global allocator wrapper
- [x] Tests for flame graph, span nesting, memory stats
- [ ] Benchmark suite hooks
- [x] Memory profiler integration tests

**Battle-test acceptance criteria**
- [x] Timed blocks record min/max/avg/count
- [x] Nested spans handled
- [x] Report sorted by total time
- [x] Minimal overhead when disabled
- [x] Flame graph output compatible with `inferno-flamegraph`

---

### `yvim_bin`

- [x] `main.rs` wiring terminal/event loop/renderer/vim engine/UI
- [x] `Editor` integrating subsystems
- [x] Input handling, rendering, LSP integration
- [x] Headless test harness with key-sequence feeding
- [x] Operator+motion black-box tests
- [x] Render output assertions for bufferline/statusline/window/cursor/grid
- [x] Terminal mode integration (`:terminal`, PTY spawn, key forwarding, screen rendering, `C-\ C-n` escape)
- [x] Terminal integration tests in headless harness
- [x] UI overlay dispatch (popup, picker, menu, dashboard, which-key) and commands
- [x] Notification wiring from editor operations
- [x] Startup dashboard shown when no file argument
- [-] Monolithic integration crate
- [ ] Full E2E terminal tests with a real shell
- [ ] Startup time <50ms benchmark

**Battle-test acceptance criteria**
- [x] Editor starts without panic
- [x] Key sequences produce expected buffer state
- [ ] LSP lifecycle works end-to-end
- [ ] Graceful shutdown on signals

---

## Cross-Cutting Concerns

- [x] Error handling: every crate uses `thiserror`; binary uses `eyre`
- [x] Tracing: spans cover hot paths
- [x] Dead dependencies removed from `yvim_buffer`, `yvim_renderer`, `yvim_event_loop`
- [ ] All `#[allow(dead_code)]` justified or removed
- [x] Workspace-wide `cargo clippy --workspace -- -D warnings` clean
- [x] Workspace-wide `cargo fmt` clean
- [x] Workspace-wide `cargo test --workspace` passes
- [x] Property-based tests added to foundational crates (`yvim_rope`)
- [ ] Fuzz targets for rope, input parser, ex parser
- [x] Benchmark suite in `benches/` (`yvim_rope`)
- [x] CI script (`scripts/ci.sh`) runs check/test/clippy/fmt
- [x] `AGENTS.md` updated to reflect current conventions
