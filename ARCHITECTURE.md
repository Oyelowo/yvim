# YVIM — World-Class Terminal Editor Architecture

> Built entirely in Rust. Zero dependencies on ratatui, crossterm, or similar.
> All terminal I/O, rendering, event handling, and UI implemented from scratch.

---

## 1. EXHAUSTIVE FEATURE CHECKLIST

### 1.1 Core Vim Compatibility (100% motion/operator coverage)

| Category | Feature | Priority | Status |
|----------|---------|----------|--------|
| **Modes** | Normal mode | P0 | — |
| | Insert mode (i, I, a, A, o, O, gi, gI) | P0 | — |
| | Visual mode (char, line, block) | P0 | — |
| | Visual-line mode | P0 | — |
| | Visual-block mode (rectangular selection) | P0 | — |
| | Select mode | P1 | — |
| | Replace mode (R, gR) | P1 | — |
| | Command-line mode (/, ?, :, etc.) | P0 | — |
| | Terminal mode | P0 | Done |
| | Ex mode | P2 | — |
| | Operator-pending mode | P0 | — |
| | Insert-normal (C-o) | P1 | — |
| | Insert-visual (C-o + visual) | P2 | — |

### 1.2 Motions (Complete Vim Motion Set)

| Category | Motions |
|----------|---------|
| **Character** | `h` `j` `k` `l`, arrow keys |
| **Word** | `w` `W` `e` `E` `b` `B` `ge` `gE` |
| **Line** | `0` `^` `$` `g_` `+` `-` `_` |
| **Screen** | `H` `M` `L` `gg` `G` `n%` `gk` `gj` |
| **Search** | `f` `F` `t` `T` `;` `,` `/` `?` `n` `N` |
| **Text Objects** | `aw` `iw` `aW` `iW` `as` `is` `ap` `ip` `a[` `i[` `a]` `i]` `a(` `i(` `a)` `i)` `a<` `i<` `a>` `i>` `a{` `i{` `a}` `i}` `a"` `i"` `a'` `i'` `` a` `` `` i` `` `at` `it` `a/` `i/` etc. |
| **Marks** | `` `a `` `'a` `` `0 `` `` `" `` `` `. `` `` `` `` `^` `` ```` `` `[` `` `]` `ma` `mA` etc., global marks |
| **Jumps** | `C-o` `C-i` `''` ` `` ` `` `[` `]` `(` `)` `{` `}` |
| **Scroll** | `C-e` `C-y` `C-d` `C-u` `C-f` `C-b` `zt` `zz` `zb` |
| **Tags** | `C-]` `C-t` `g]` `g<C-]>` |

### 1.3 Operators (Complete Vim Operator Set)

| Operator | Action |
|----------|--------|
| `c` | change |
| `d` | delete |
| `y` | yank |
| `>` `<` | indent/shift |
| `=` | auto-indent / format (LSP) |
| `g~` `gu` `gU` | swap case / lowercase / uppercase |
| `!` | filter through external command |
| `gq` | format (textwidth/LSP) |
| `gw` | format, keep cursor |
| `g?` | rot13 |
| `zf` | fold creation |
| `J` `gJ` | join lines |
| `p` `P` | put |
| `gp` `gP` | put, leave cursor after |
| `[` `]` `]` | (with motions for various LSP actions) |

### 1.4 Registers (Full Vim Register System)

| Register | Description |
|----------|-------------|
| `"` | unnamed |
| `0-9` | numbered (yank/delete history) |
| `a-z` | named |
| `A-Z` | named append |
| `*` `+` | system clipboard |
| `~` | drag'n'drop |
| `/` | last search pattern |
| `:` | last command-line |
| `.` | last inserted text |
| `%` | current file name |
| `#` | alternate file name |
| `=` | expression register (calc) |
| `_` | black hole |
| `+` | X11 primary selection |

### 1.5 Editing Features

| Feature | Description |
|---------|-------------|
| Undo/Redo | `u` `C-r`, undo tree (persistent) |
| Repeat | `.` command |
| Macros | `q` `@` `@@` |
| Dot-repeat | Works with plugins via `vim-repeat` semantics |
| Autocomplete | Built-in + LSP |
| Snippets | LuaSnip-compatible engine |
| Commenting | `gc` `gcc` (treesitter-aware) |
| Surround | `ys` `cs` `ds` `S` (vim-surround compatible) |
| Multiple cursors | Native multi-cursor with visual block + `I`/`A`/`c` |
| Text-case | `ga` for coercion, `g~` `gu` `gU` |
| Alignment | `ga` (easy-align equivalent) |
| Exchange | `cx` (vim-exchange) |
| Sort | `:'<,'>sort` etc. |
| Substitute | `:%s///g` with live preview |
| Global | `:%g//` `:%v//` |

### 1.6 File Tree / Explorer (Oil.nvim + Neo-tree Equivalent)

| Feature | Description |
|---------|-------------|
| Hierarchical view | Collapsible directory tree |
| Oil.nvim mode | Edit filesystem like a buffer (`-` to open parent) |
| Bulk rename | Multi-file rename in a buffer |
| File operations | Create, delete, rename, copy, paste, cut |
| Git integration | Status indicators, stage/unstage, diff |
| Diagnostics | LSP error/warning/hint/info icons |
| Icons | Filetype icons |
| Filtering | Hidden files toggle, custom filters |
| Preview | File preview pane |
| Bookmarks | Quick access to common directories |
| Floating | Float window mode |
| Split modes | Left, right, float, full-screen |
| Drag & drop | Mouse support for file movement |
| Clipboard | Cross-pane file operations |

### 1.7 Fuzzy Finder (Telescope Equivalent)

| Feature | Description |
|---------|-------------|
| Find files | `C-p` / `<leader>ff` |
| Live grep | `C-s` / `<leader>fg` (ripgrep integration) |
| Buffers | `<leader>fb` |
| Git files | `<leader>gf` |
| Oldfiles | `<leader>fo` |
| LSP symbols | `<leader>fs` |
| LSP references | `gr` |
| LSP diagnostics | `<leader>fd` |
| Keymaps | `<leader>fk` |
| Help tags | `<leader>fh` |
| Commands | `<leader>fc` |
| Colorschemes | `<leader>fC` |
| Jumplist | `<leader>fj` |
| Marks | `<leader>fm` |
| Registers | `<leader>fr` |
| Spell suggestions | `z=` |
| Man pages | `<leader>fM` |
| Pickers | Extensible picker API |
| Preview | Syntax-highlighted preview with scroll |
| Multi-select | `TAB` to select multiple, send to qflist |
| Sorting | Frecency, fuzzy, exact |
| Sorters | fzf-native algorithm in Rust |
| Layout strategies | horizontal, vertical, cursor, ivy, dropdown |
| Extensions | Easy to add custom pickers |

### 1.8 Which-key & Keymap System

| Feature | Description |
|---------|-------------|
| Popup hints | Delayed popup showing available keys |
| Group labels | Named groups (`<leader>g` = "Git") |
| Nested prefixes | Unlimited nesting |
| Icons | Icon support in which-key |
| Modes | Separate trees for n/v/x/o/i/t |
| Spelling | Show spelling suggestions inline |
| Registers | Show register contents |
| Presets | Common preset groups (text-objects, motions) |
| Keymap DSL | Lua-like but Rust-native config |
| Buffer-local | Per-buffer keymaps |
| Nowait | `nowait` keymap option |
| Silent | `silent` keymap option |
| Expr | `expr` keymaps |
| Callback | Lua/Rust function callbacks |
| Description | Human-readable descriptions for all maps |

### 1.9 Buffer/Tab/Window Management (Bufferline Equivalent)

| Feature | Description |
|---------|-------------|
| Tab bar | Visual tabs with file icon + name |
| Buffer sorting | By directory, extension, last used, etc. |
| Buffer close | Middle-click or `x` button, preserve layout |
| Buffer pinning | Pin important buffers |
| Buffer groups | Group by directory, filetype |
| Diagnostics | Error/warning indicators on tabs |
| Modified indicator | Dot when buffer is modified |
| Read-only indicator | Lock icon |
| Pick mode | `gb` to pick buffer by letter |
| Close icons | `X` on hover or always visible |
| Hover events | Mouse hover effects |
| Animations | Smooth tab transitions |
| Custom areas | Git branch, LSP status in tabline |
| Window splits | `C-w` `s` `v` `o` `c` `T` etc. |
| Window navigation | `C-w` `h/j/k/l` or `C-h/j/k/l` |
| Window resize | `C-w` `+/-/</>/=` |
| Window equalize | `C-w` `=` |
| Window swap | `C-w` `x` `r` `R` |
| Window zoom | `C-w` `o` (maximize) |
| Window preview | Preview window for references |
| Floating windows | LSP hover, signatures, pickers |

### 1.10 Terminal Integration

| Feature | Description |
|---------|-------------|
| Built-in terminal | `term://` protocol |
| Toggle terminal | `C-\` float/dock terminal |
| Multiple terminals | Named terminal instances |
| Terminal mode | Full terminal mode with `C-\ C-n` escape |
| Send to terminal | Send text/selection to terminal |
| Auto-scroll | Scroll to bottom on output |
| Line numbering | Hide line numbers in terminal |
| Start insert | Auto-enter insert in terminal |
| Direction | Horizontal, vertical, float, tab |
| Size | Configurable size |
| Close on exit | Auto-close when process exits |
| Scrollback | Configurable scrollback buffer |
| Shell selection | Per-terminal shell override |
| Lazygit | Special lazygit terminal |

### 1.11 Git Integration (Lazygit + Gitsigns Equivalent)

| Feature | Description |
|---------|-------------|
| Lazygit toggle | `<leader>gg` opens lazygit in float |
| Signs in gutter | Added/modified/removed line indicators |
| Blame line | Virtual text showing `git blame` |
| Hunk navigation | `]c` `[c` for next/prev hunk |
| Hunk preview | Preview hunk in float |
| Stage hunk | `<leader>gs` stage current hunk |
| Reset hunk | `<leader>gr` reset current hunk |
| Stage buffer | `<leader>gS` |
| Diff against index | `<leader>gd` |
| Diff against last commit | `<leader>gD` |
| Create blame buffer | `<leader>gb` |
| Open file in browser | `<leader>gB` |
| Repository open | `<leader>go` |
| Conflict resolution | 3-way merge UI |
| Rebase helper | Interactive rebase editor |
| Commit staging | Stage/unstage interactively |
| Stash management | List, apply, drop, pop stashes |
| Branch management | Checkout, create, delete, merge |
| Log viewer | `git log --oneline --graph` view |
| Reflog | `git reflog` viewer |
| Bisect | `git bisect` helper |
| Worktrees | Git worktree support |

### 1.12 LSP (Native LSP Client)

| Feature | Description |
|---------|-------------|
| LSP attach | Auto-attach on filetype |
| Diagnostics | Underlines, signs, virtual text, float |
| Go to definition | `gd` |
| Go to declaration | `gD` |
| Go to type definition | `gy` |
| Go to implementation | `gi` |
| Find references | `gr` |
| Hover | `K` |
| Signature help | Triggered on `(` `,` |
| Rename | `<leader>rn` |
| Code action | `<leader>ca` |
| Code lens | Inline actionable hints |
| Formatting | `<leader>cf` / on-save |
| Range formatting | Visual mode `<leader>cf` |
| Document symbols | `<leader>fs` |
| Workspace symbols | `<leader>fS` |
| Incoming calls | `<leader>ci` |
| Outgoing calls | `<leader>co` |
| Document highlight | Highlight symbol under cursor |
| Inlay hints | Type hints, parameter hints |
| Semantic tokens | Full semantic highlighting |
| Code folding | LSP-based folding |
| Selection range | `C-]` expand selection |
| Linked editing | Rename `<tag>` pairs |
| Call hierarchy | Incoming/outgoing call tree |
| Type hierarchy | Subtype/supertype tree |
| Workspace folders | Multi-root workspace support |
| Progress | LSP progress notifications |
| Message handlers | `window/showMessage` etc. |
| Snippet completion | LSP snippet support |
| Completion trigger | Trigger characters, manual |
| Completion item resolve | Lazy resolve for docs |
| Completion sources | LSP, buffer, path, snippets, custom |

### 1.13 Syntax Highlighting & Treesitter

| Feature | Description |
|---------|-------------|
| Treesitter parser | Native tree-sitter integration |
| Highlight queries | Custom highlight queries per language |
| Injection | Language injection (markdown code blocks, etc.) |
| Indents | Treesitter-based indentation |
| Folds | Treesitter-based folding |
| Text objects | Treesitter text objects (`af`/`if` for function, etc.) |
| Selection | Incremental selection `gnn` `grn` `grc` |
| Playground | Query editor / playground |
| Rainbow parens | Color-matched brackets |
| Rainbow indent | Indentation guides |
| Rainbow delimiters | Treesitter-aware bracket matching |
| Context | Sticky scroll / function context |
| Spell checking | Treesitter-aware spell checking |
| Conceal | Hide markup syntax |
| Latex | Full LaTeX support |
| Markdown | Live preview, TOC, etc. |
| Comment strings | Treesitter-aware comment detection |
| Parser management | Auto-install, update parsers |
| Custom parsers | Easy to add new languages |

### 1.14 Status Line & Winbar

| Feature | Description |
|---------|-------------|
| Mode indicator | Current mode with color |
| Git branch | Current branch name |
| Git diff | +/~/- counts |
| Diagnostics | Error/warning/hint/info counts |
| File path | Relative path with icon |
| Filetype | Filetype icon + name |
| Encoding | File encoding |
| File format | Line endings |
| Line/column | `Ln 12, Col 34` |
| Total lines | Total line count |
| Progress | Top % or bottom indicator |
| LSP status | Current LSP activity |
| Macro recording | Show recording register |
| Search count | `2/15` for searches |
| Time | Optional clock |
| Battery | Optional battery indicator |
| Clickable | Mouse-clickable components |
| Winbar | Breadcrumbs / navic per-window |
| Inactive style | Dimmed inactive windows |
| Global statusline | Single statusline for all windows |

### 1.15 Notifications & UI

| Feature | Description |
|---------|-------------|
| Toast notifications | Non-blocking notifications |
| Notification history | Browse past notifications |
| Progress spinners | LSP progress with spinner |
| Input dialogs | `vim.ui.input` equivalent |
| Select dialogs | `vim.ui.select` equivalent |
| Confirm dialogs | Yes/no/cancel prompts |
| Colorscheme picker | Live preview |
| Startup screen | Dashboard / alpha equivalent |
| Session manager | Auto-save/restore sessions |
| Project manager | Project-centric session switching |
| Zen mode | Distraction-free writing |
| Twilight | Dim inactive code |
| Indent guides | Vertical indent lines |
| Colorizer | Hex/rgb color preview |
| Virt column | Color column at multiple positions |
| Smooth scrolling | Animated scroll |
| Scrollbar | Floating scrollbar |
| Cursor line | Highlight current line |
| Cursor column | Highlight current column |
| Number toggle | Absolute/relative/hybrid |
| Sign column | Git, diagnostics, marks |
| Fold column | Visual fold indicators |
| Color column | Ruler at specific columns |
| Matchparen | Highlight matching bracket |
| Cursor word | Highlight word under cursor |
| Illumination | LSP-based symbol highlighting |
| Virtual text | Inlay hints, git blame, diagnostics |
| Float borders | Styled borders on all floats |
| Winblend | Transparent floating windows |
| Conceal level | Hide syntax elements |
| Listchars | Show tabs, trailing spaces, etc. |
| Fillchars | Custom fill characters |
| Ruler | Status bar info |
| Shortmess | Shorten messages |
| Showcmd | Show partial command |
| Showmode | Show current mode |
| Concealcursor | Conceal in specific modes |
| Cursor shape | Block/line/underline per mode |
| Mouse | Full mouse support |
| Clipboard | System clipboard integration |
| Title | Set window title |
| Icon | Set window icon (GUI) |

### 1.16 Completion System

| Feature | Description |
|---------|-------------|
| Auto-trigger | On type, trigger chars |
| Manual trigger | `C-space` |
| Sources | LSP, buffer, path, snippets, cmdline |
| Snippets | VSCode snippet format, LuaSnip engine |
| Kind icons | Icon per completion kind |
| Documentation | Scrollable docs popup |
| Signature help | Parameter hints |
| Ghost text | Inline completion preview |
| Menu formatting | Customizable menu appearance |
| Confirm behavior | Insert/replace/select |
| Preselect | Preselect first item |
| Matching | Fuzzy, prefix, exact |
| Sorting | Sort by relevance, kind, etc. |
| Filtering | Filter by kind, source |
| Commit characters | Auto-commit on `.` `(` etc. |
| Experimental | `nvim_buf_set_extmark` based |
| Command line | `:` `/` `?` completion |
| Path completion | In command line and insert |
| Buffer words | Words from all buffers |
| emoji/nerd | Icon completions |
| calc | Calculator in completion |
| nvim-lua | Neovim Lua API completion |
| crates | Cargo.toml crate completion |
| Dictionary | Spell dictionary completion |
| Thesaurus | Synonym completion |
| Buffer lines | Full-line completion |
| TabNine | AI completion integration |
| Copilot | GitHub Copilot integration |

### 1.17 Session & Project Management

| Feature | Description |
|---------|-------------|
| Auto-save | Save session on exit |
| Auto-restore | Restore on startup |
| Project switch | `<leader>fp` switch projects |
| Project search | Find projects by path |
| Root detection | `.git`, `Cargo.toml`, etc. |
| Per-project settings | `.nvim.lua` local config |
| Workspace symbols | Cross-file symbol navigation |
| Session lens | Telescope picker for sessions |
| Bookmarked files | Per-project bookmarks |
| Recent files | Per-project recent files |
| Startup dashboard | Project-centric startup |

### 1.18 Performance & Architecture

| Feature | Description |
|---------|-------------|
| Async everything | Non-blocking I/O |
| Parallel parsing | Treesitter in parallel |
| Incremental rendering | Only redraw changed cells |
| GPU rendering | Optional GPU backend |
| Large files | >100MB file handling |
| Binary files | Hex editor mode |
| Memory mapped I/O | For very large files |
| Lazy loading | On-demand plugin loading |
| Startup time | <50ms cold start |
| Event loop | Custom async runtime |
| Thread pool | For CPU-intensive tasks |
| Zero-copy | Where possible |
| Arena allocators | For temporary data |
| Lock-free structures | For hot paths |
| SIMD | For text search/render |
| Profile | Built-in profiler |
| Benchmark suite | Automated benchmarks |
| Memory profiler | Track allocations |
| Flame graphs | CPU profiling output |

### 1.19 Configuration & Extensibility

| Feature | Description |
|---------|-------------|
| Lua config | Full Lua 5.1 / LuaJIT compatibility |
| Rust plugins | Native Rust plugin API |
| Remote plugins | RPC-based external plugins |
| Autocommands | `autocmd` / `nvim_create_autocmd` |
| User commands | `command` / `nvim_create_user_command` |
| Options | All vim options + custom |
| Variables | `g:`, `b:`, `w:`, `t:`, `v:` scopes |
| Functions | `vim.fn.*` equivalent |
| API | Full `nvim_*` API compatibility |
| RPC | MsgPack-RPC for external tools |
| UI protocol | External GUI support |
| Color schemes | Vim + Treesitter highlight groups |
| Plugin manager | Built-in lazy.nvim equivalent |
| Health check | `:checkhealth` equivalent |
| Docs | In-editor help system |
| Man pages | `:Man` viewer |

---

## 2. CRATE STRUCTURE

```
yvim/
├── Cargo.toml                          # Workspace root
├── crates/
│   ├── yvim_core/                      # Core data structures, types, errors
│   ├── yvim_buffer/                    # Buffer management, rope data structure
│   ├── yvim_rope/                      # Rope (immutable string with O(log n) edits)
│   ├── yvim_terminal/                  # Raw terminal I/O, escape sequences, terminfo
│   ├── yvim_renderer/                  # Grid renderer, damage tracking, double buffer
│   ├── yvim_event_loop/                # Async event loop, key input, timers, signals
│   ├── yvim_vim_engine/                # Vim modal state machine, motions, operators
│   ├── yvim_vim_motions/               # All vim motion implementations
│   ├── yvim_vim_operators/             # All vim operator implementations
│   ├── yvim_vim_registers/             # Register system
│   ├── yvim_vim_marks/                 # Mark system (local + global)
│   ├── yvim_vim_jumplist/              # Jump list (C-o / C-i)
│   ├── yvim_vim_changelist/            # Change list (g; / g,)
│   ├── yvim_vim_search/                # Search (/ ? n N * # g* g#)
│   ├── yvim_vim_macros/                # Macro recording and playback
│   ├── yvim_vim_undo/                  # Undo tree with persistent undo
│   ├── yvim_vim_ex/                    # Ex command parser and executor
│   ├── yvim_vim_substitute/            # :s command with live preview
│   ├── yvim_vim_global/                # :g :v commands
│   ├── yvim_syntax/                    # Syntax highlighting engine
│   ├── yvim_treesitter/                # Tree-sitter integration
│   ├── yvim_lsp/                       # LSP client implementation
│   ├── yvim_lsp_types/                 # LSP type definitions (jsonrpc + LSP spec)
│   ├── yvim_completion/                # Completion engine
│   ├── yvim_snippets/                  # Snippet engine
│   ├── yvim_ui/                        # UI framework (windows, floats, grids)
│   ├── yvim_ui_tree/                   # File tree / Neo-tree equivalent
│   ├── yvim_ui_picker/                 # Fuzzy finder / Telescope equivalent
│   ├── yvim_ui_which_key/              # Key hint popup
│   ├── yvim_ui_bufferline/             # Buffer/tab bar
│   ├── yvim_ui_statusline/             # Status line / Winbar
│   ├── yvim_ui_notify/                 # Notification system
│   ├── yvim_ui_dashboard/              # Startup dashboard
│   ├── yvim_ui_terminal/               # Terminal emulation (VT parser + PTY-backed shell)
│   ├── yvim_ui_popup/                  # Popup/dialog framework
│   ├── yvim_ui_menu/                   # Menu/select/input dialogs
│   ├── yvim_git/                       # Git integration
│   ├── yvim_git_signs/                 # Gitsigns equivalent
│   ├── yvim_session/                   # Session management
│   ├── yvim_project/                   # Project/workspace management
│   ├── yvim_keymap/                    # Keymap DSL and resolver
│   ├── yvim_config/                    # Configuration system (Lua + Rust)
│   ├── yvim_plugin/                    # Plugin system
│   ├── yvim_rpc/                       # MsgPack-RPC server/client
│   ├── yvim_api/                       # nvim-compatible API
│   ├── yvim_io/                        # Async I/O, file watching
│   ├── yvim_process/                   # Process spawning, Unix PTY, async I/O
│   ├── yvim_clipboard/                 # Clipboard integration
│   ├── yvim_colors/                    # Color scheme engine
│   ├── yvim_theme/                     # Theme definitions
│   ├── yvim_health/                    # Health check system
│   ├── yvim_docs/                      # Help system
│   ├── yvim_profiler/                  # Performance profiler
│   └── yvim_bin/                       # Main binary
├── docs/
│   ├── API.md
│   ├── CONFIGURATION.md
│   ├── PLUGIN_GUIDE.md
│   └── MOTIONS.md
├── scripts/
│   └── build.rs
└── tests/
    ├── integration/
    ├── unit/
    └── e2e/
```

---

## 3. KEY DATA STRUCTURES

### 3.1 Rope (yvim_rope)

```rust
use std::sync::Arc;

/// Immutable rope data structure for efficient text editing.
/// Uses a B-tree variant with copy-on-write for O(log n) insert/delete.
pub struct Rope {
    root: Arc<Node>,
    len: usize,
    line_breaks: usize,
}

enum Node {
    Leaf {
        text: String,
        line_breaks: usize,
    },
    Internal {
        left: Arc<Node>,
        right: Arc<Node>,
        weight: usize,      // total chars in left subtree
        line_breaks: usize, // total line breaks in children
    },
}

impl Rope {
    pub fn new() -> Self;
    pub fn from_str(s: &str) -> Self;
    pub fn len(&self) -> usize;
    pub fn line_count(&self) -> usize;
    pub fn char_at(&self, idx: usize) -> Option<char>;
    pub fn slice(&self, range: Range<usize>) -> RopeSlice;
    pub fn insert(&self, idx: usize, text: &str) -> Self;
    pub fn delete(&self, range: Range<usize>) -> Self;
    pub fn line(&self, line_idx: usize) -> RopeSlice;
    pub fn line_to_char(&self, line_idx: usize) -> usize;
    pub fn char_to_line(&self, char_idx: usize) -> usize;
    pub fn char_to_line_col(&self, char_idx: usize) -> (usize, usize);
    pub fn line_col_to_char(&self, line: usize, col: usize) -> usize;
    pub fn to_string(&self) -> String;
    pub fn bytes_at(&self, idx: usize) -> &[u8];
}

/// A borrowed view into a rope.
pub struct RopeSlice<'a> {
    rope: &'a Rope,
    start: usize,
    end: usize,
}
```

### 3.2 Buffer (yvim_buffer)

```rust
use std::sync::Arc;
use parking_lot::RwLock;

pub struct Buffer {
    id: BufferId,
    rope: Arc<RwLock<Rope>>,
    name: Option<String>,
    file_path: Option<PathBuf>,
    file_format: FileFormat,  // unix, dos, mac
    encoding: Encoding,
    modified: bool,
    modifiable: bool,
    readonly: bool,
    buftype: BufferType,  // normal, terminal, prompt, nofile, etc.
    swapfile: bool,
    undo_tree: Arc<RwLock<UndoTree>>,
    changed_tick: u64,
    marks: HashMap<char, Mark>,
    local_options: BufferOptions,
    language: Option<LanguageId>,
    tree_sitter_tree: Option<Tree>,
    diagnostics: Vec<Diagnostic>,
    extmarks: ExtmarkMap,
    sign_placements: SignMap,
    virtual_text: Vec<VirtualTextChunk>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BufferId(pub u64);

pub struct BufferOptions {
    pub tabstop: usize,
    pub shiftwidth: usize,
    pub expandtab: bool,
    pub autoindent: bool,
    pub smartindent: bool,
    pub textwidth: usize,
    pub wrap: bool,
    pub linebreak: bool,
    pub number: bool,
    pub relativenumber: bool,
    pub cursorline: bool,
    pub cursorcolumn: bool,
    pub colorcolumn: Vec<usize>,
    pub signcolumn: SignColumnMode,
    pub foldcolumn: usize,
    pub conceallevel: u8,
    pub concealcursor: ConcealCursorMode,
    pub list: bool,
    pub spell: bool,
    pub undolevels: isize,
}

pub struct Mark {
    pub buffer: BufferId,
    pub line: usize,
    pub col: usize,
    pub global: bool,
}
```

### 3.3 Grid / Render State (yvim_renderer)

```rust
/// A single cell in the terminal grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
    pub attrs: CellAttributes,
}

bitflags! {
    pub struct CellAttributes: u16 {
        const BOLD = 1 << 0;
        const ITALIC = 1 << 1;
        const UNDERLINE = 1 << 2;
        const UNDERCURL = 1 << 3;
        const STRIKETHROUGH = 1 << 4;
        const REVERSE = 1 << 5;
        const BLINK = 1 << 6;
        const DIM = 1 << 7;
        const SUPERSCRIPT = 1 << 8;
        const SUBSCRIPT = 1 << 9;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Color {
    Default,
    Rgb(u8, u8, u8),
    Indexed(u8),
}

/// Double-buffered terminal grid.
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Cell>,         // Current frame
    prev_cells: Vec<Cell>,    // Previous frame
    cursor: CursorState,
    damage: DamageTracker,
}

pub struct CursorState {
    pub row: usize,
    pub col: usize,
    pub shape: CursorShape,
    pub blink: bool,
    pub visible: bool,
}

pub enum CursorShape {
    Block,
    Line,
    Underline,
}

pub struct DamageTracker {
    rows: Vec<RowDamage>,
}

enum RowDamage {
    None,
    Partial(Range<usize>),
    Full,
}
```

### 3.4 Window & Layout Tree (yvim_ui)

```rust
pub struct Window {
    id: WindowId,
    buffer: BufferId,
    width: usize,
    height: usize,
    row: usize,
    col: usize,
    view: ViewState,
    options: WindowOptions,
    statusline: Option<StatuslineConfig>,
    winbar: Option<WinbarConfig>,
    fold_state: FoldState,
    float_config: Option<FloatConfig>,
}

pub struct ViewState {
    pub top_line: usize,      // 0-indexed line at top of window
    pub left_col: usize,      // 0-indexed column at left
    pub cursor: CursorPosition,
    pub want_col: Option<usize>, // Desired column for vertical movement
    pub smooth_scroll: f64,   // Fractional offset for smooth scroll
}

pub struct CursorPosition {
    pub line: usize,          // 0-indexed
    pub col: usize,           // byte column
    pub col_display: usize,   // display column (accounts for tabs, wide chars)
}

/// Binary tree layout manager.
pub enum LayoutNode {
    Leaf(WindowId),
    Split {
        direction: SplitDirection,
        ratio: f64,  // 0.0-1.0, left/top ratio
        left: Box<LayoutNode>,
        right: Box<LayoutNode>,
    },
}

pub enum SplitDirection {
    Horizontal,  // Side by side
    Vertical,    // Stacked
}

pub struct Tabpage {
    id: TabpageId,
    root_layout: LayoutNode,
    windows: HashMap<WindowId, Window>,
    current_window: WindowId,
}
```

### 3.5 Vim State Machine (yvim_vim_engine)

```rust
pub struct VimState {
    pub mode: Mode,
    pub mode_before_operator: Option<Mode>,
    pub visual_selection: Option<VisualSelection>,
    pub operator_pending: Option<Operator>,
    pub count: Option<usize>,
    pub register: Option<char>,
    pub input_buffer: Vec<KeyEvent>,
    pub macro_recording: Option<char>,
    pub macro_playback: Option<Vec<KeyEvent>>,
    pub last_change: Option<ChangeRecord>,
    pub last_search: Option<SearchRecord>,
    pub last_substitute: Option<SubstituteRecord>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Normal,
    Insert,
    Replace,
    Visual(VisualMode),
    Select(SelectMode),
    CommandLine,
    Ex,
    Terminal,
    OperatorPending,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VisualMode {
    Char,
    Line,
    Block,
}

pub struct VisualSelection {
    pub anchor: CursorPosition,
    pub cursor: CursorPosition,
    pub mode: VisualMode,
}

#[derive(Clone, Debug)]
pub enum Operator {
    Change,
    Delete,
    Yank,
    ShiftRight,
    ShiftLeft,
    Indent,
    UpperCase,
    LowerCase,
    SwapCase,
    Filter { command: String },
    Format,
    FormatKeepCursor,
    Join,
    JoinNoSpace,
    Fold,
    FoldOpen,
    FoldClose,
}

#[derive(Clone, Debug)]
pub struct MotionResult {
    pub start: CursorPosition,
    pub end: CursorPosition,
    pub motion_type: MotionType,
    pub inclusive: bool,
    pub linewise: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MotionType {
    Charwise,
    Linewise,
    Blockwise,
}
```

### 3.6 Register System (yvim_vim_registers)

```rust
pub struct RegisterManager {
    unnamed: RegisterContent,
    small_delete: RegisterContent,
    numbered: [RegisterContent; 10],
    named: HashMap<char, RegisterContent>,
    read_only: HashMap<char, RegisterContent>,
    selection: [RegisterContent; 2],  // * and +
    black_hole: (),
    expression: String,
    search_pattern: String,
    last_command: String,
}

#[derive(Clone, Debug)]
pub struct RegisterContent {
    pub lines: Vec<String>,
    pub reg_type: RegisterType,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RegisterType {
    Charwise,
    Linewise,
    Blockwise { width: usize },
}
```

### 3.7 Undo Tree (yvim_vim_undo)

```rust
pub struct UndoTree {
    nodes: Vec<UndoNode>,
    current: UndoNodeId,
    root: UndoNodeId,
    save_points: Vec<UndoNodeId>,
    max_levels: usize,
    persistent_path: Option<PathBuf>,
}

pub struct UndoNode {
    pub id: UndoNodeId,
    pub parent: Option<UndoNodeId>,
    pub children: Vec<UndoNodeId>,
    pub change: Change,
    pub timestamp: SystemTime,
    pub seq: u64,
}

pub enum Change {
    Insert { pos: usize, text: String },
    Delete { pos: usize, old_text: String },
    Replace { pos: usize, old_text: String, new_text: String },
    Compound(Vec<Change>),
}

impl UndoTree {
    pub fn undo(&mut self) -> Option<Change>;
    pub fn redo(&mut self) -> Option<Change>;
    pub fn undo_to(&mut self, node: UndoNodeId);
    pub fn time_travel(&mut self, timestamp: SystemTime, before: bool);
    pub fn save_persistent(&self) -> io::Result<()>;
    pub fn load_persistent(&mut self) -> io::Result<()>;
}
```

### 3.8 Terminal Emulator (yvim_ui_terminal)

`yvim_ui_terminal` is a self-contained VT100/xterm terminal emulator. It is built on top of `yvim_process::UnixPty` for Unix-like systems and can drive interactive shells (e.g. `bash`, `zsh`) directly.

```rust
pub struct TerminalEmulator {
    id: TerminalId,
    screen: Screen,
    alternate: Option<Screen>,
    parser: VtParser,
    process: Option<Box<dyn TerminalProcess>>,
    shell: String,
    cwd: PathBuf,
    title: String,
    icon_name: String,
    bracketed_paste: bool,
}
```

Key capabilities:

- **PTY-backed shells**: `TerminalEmulator::spawn()` creates a pseudo-terminal, runs the user's configured shell, and forwards bytes between the shell and the VT parser.
- **VT parser**: state-machine parser for CSI, OSC, DCS and ESC sequences (cursor movement, SGR colors, scroll regions, alternate screen, title/icon name, bracketed paste, etc.).
- **Screen model**: row/cell grid with scrollback, scroll regions, insert/delete lines, reverse index, and save/restore cursor.
- **Terminal manager**: `TerminalManager` owns multiple emulators by ID, allowing splits, named terminals, and attachment/detachment from a running process.
- **Editor integration**: `yvim_bin` owns the `TerminalManager`, opens terminals via `:terminal`, routes Terminal-mode keystrokes through `yvim_ui_terminal::input::encode_key_event`, polls shell output on `Event::Idle`, and renders the emulator's `Screen` into a window via `yvim_ui_render`.

```rust
pub struct VtParser {
    state: ParserState,
    params: Vec<u16>,
    intermediates: Vec<u8>,
    osc_buffer: String,
    dcs_buffer: Vec<u8>,
    utf8_parser: Utf8Parser,
}

pub struct AlternateScreen {
    primary: Screen,
    alternate: Screen,
    active: ScreenId,
    saved_cursor: Option<CursorState>,
}

pub struct Screen {
    rows: Vec<Row>,
    scroll_region: (usize, usize),
    modes: ScreenModes,
}

bitflags! {
    pub struct ScreenModes: u32 {
        const INSERT = 1 << 0;
        const ORIGIN = 1 << 1;
        const WRAP = 1 << 2;
        const REVERSE = 1 << 3;
        const COL132 = 1 << 4;
        const CURSOR_VISIBLE = 1 << 5;
        const ALTERNATE_SCREEN = 1 << 6;
        const BRACKETED_PASTE = 1 << 7;
        const FOCUS_EVENTS = 1 << 8;
        const MOUSE = 1 << 9;
    }
}
```

### 3.9 LSP Client (yvim_lsp)

```rust
pub struct LspClient {
    server_id: ServerId,
    process: Child,
    jsonrpc: JsonRpcConnection,
    capabilities: ServerCapabilities,
    workspace_folders: Vec<WorkspaceFolder>,
    documents: HashMap<BufferId, TextDocumentItem>,
    diagnostics: HashMap<BufferId, Vec<Diagnostic>>,
    pending_requests: HashMap<RequestId, PendingRequest>,
    code_lens: HashMap<BufferId, Vec<CodeLens>>,
    inlay_hints: HashMap<BufferId, Vec<InlayHint>>,
}

pub struct JsonRpcConnection {
    reader: BufReader<ChildStdout>,
    writer: BufWriter<ChildStdin>,
    next_id: AtomicU64,
    notification_handlers: HashMap<String, Box<dyn NotificationHandler>>,
    request_handlers: HashMap<String, Box<dyn RequestHandler>>,
}

pub struct TextDocumentSync {
    pub open_close: bool,
    pub change: TextDocumentSyncKind,
    pub will_save: bool,
    pub will_save_wait_until: bool,
    pub save: Option<SaveOptions>,
}

pub enum TextDocumentSyncKind {
    None = 0,
    Full = 1,
    Incremental = 2,
}
```

### 3.10 Event Loop (yvim_event_loop)

```rust
pub struct EventLoop {
    terminal_input: TerminalInput,
    signal_handler: SignalHandler,
    timer_heap: BinaryHeap<Timer>,
    command_queue: SegQueue<Command>,
    redraw_scheduler: RedrawScheduler,
    running: AtomicBool,
}

pub enum Event {
    Key(KeyEvent),
    Mouse(MouseEvent),
    FocusGained,
    FocusLost,
    Resize { width: usize, height: usize },
    Signal(Signal),
    Timer(TimerId),
    LspMessage(ServerId, LspMessage),
    FileChanged { path: PathBuf },
    ProcessOutput { id: ProcessId, data: Vec<u8> },
    ProcessExit { id: ProcessId, status: ExitStatus },
    User(String),
}

pub struct KeyEvent {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
    pub kind: KeyEventKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyCode {
    Char(char),
    F(u8),
    Backspace,
    Enter,
    Left, Right, Up, Down,
    Home, End, PageUp, PageDown,
    Tab, BackTab,
    Delete, Insert,
    Escape,
    Null,
    CapsLock, ScrollLock, NumLock,
    PrintScreen, Pause,
    Menu,
    KeypadBegin,
    Media(MediaKeyCode),
    Modifier(ModifierKeyCode),
}

pub struct RedrawScheduler {
    pending: AtomicBool,
    vsync: VSyncConfig,
    max_fps: u32,
    last_frame: Instant,
}
```

### 3.11 File Tree (yvim_ui_tree)

```rust
pub struct FileTree {
    root_entries: Vec<TreeEntry>,
    state: TreeState,
    git_status: GitStatusMap,
    diagnostics: DiagnosticMap,
    renderer: TreeRenderer,
    oil_mode: Option<OilState>,
}

pub struct TreeEntry {
    pub path: PathBuf,
    pub name: String,
    pub entry_type: EntryType,
    pub expanded: bool,
    pub children: Vec<TreeEntry>,
    pub depth: usize,
    pub git_status: Option<GitStatus>,
    pub diagnostics: Vec<DiagnosticSeverity>,
    pub icon: char,
    pub highlight: String,
}

pub enum EntryType {
    File { size: u64, modified: SystemTime },
    Directory { child_count: usize },
    Symlink { target: PathBuf },
}

pub struct OilState {
    pub entries: Vec<OilEntry>,
    pub original_paths: HashMap<usize, PathBuf>,
    pub buffer: BufferId,
}

pub struct OilEntry {
    pub display_line: String,
    pub path: PathBuf,
    pub operation: OilOperation,
}

pub enum OilOperation {
    None,
    Create,
    Delete,
    Move { to: PathBuf },
    Copy { to: PathBuf },
    Rename { new_name: String },
}
```

### 3.12 Picker / Fuzzy Finder (yvim_ui_picker)

```rust
pub struct Picker {
    items: Vec<PickerItem>,
    filtered: Vec<usize>,
    query: String,
    cursor: usize,
    selection: HashSet<usize>,
    preview: PreviewState,
    sorter: Box<dyn Sorter>,
    scorer: Box<dyn Scorer>,
    layout: PickerLayout,
    prompt: PromptState,
    multi_select: bool,
    on_select: Option<Box<dyn Fn(&PickerItem) + Send>>,
    on_multi_select: Option<Box<dyn Fn(&[PickerItem]) + Send>>,
}

pub struct PickerItem {
    pub id: usize,
    pub text: String,
    pub ordinal: String,
    pub display: Vec<DisplayChunk>,
    pub preview_text: Option<String>,
    pub preview_path: Option<PathBuf>,
    pub highlights: Vec<MatchHighlight>,
    pub kind: Option<String>,
    pub icon: Option<char>,
}

pub trait Scorer: Send + Sync {
    fn score(&self, query: &str, candidate: &str) -> Option<f64>;
    fn match_indices(&self, query: &str, candidate: &str) -> Option<Vec<usize>>;
}

pub struct FzfScorer {
    case_sensitive: bool,
    normalize: bool,
}

impl Scorer for FzfScorer {
    /// fzf algorithm: bonus-based scoring with position tracking
    fn score(&self, query: &str, candidate: &str) -> Option<f64>;
    fn match_indices(&self, query: &str, candidate: &str) -> Option<Vec<usize>>;
}

pub enum PickerLayout {
    Horizontal { preview_width: usize },
    Vertical { preview_height: usize },
    Center { width: usize, height: usize },
    Cursor { width: usize, height: usize },
    Ivy { height: usize },
    Dropdown { width: usize, height: usize },
}
```

### 3.13 Keymap System (yvim_keymap)

```rust
pub struct KeymapTree {
    roots: HashMap<Mode, KeymapNode>,
    timeout: Duration,
    timeoutlen: Duration,
}

pub struct KeymapNode {
    action: Option<KeyAction>,
    children: HashMap<KeyEvent, KeymapNode>,
    desc: Option<String>,
    silent: bool,
    noremap: bool,
    expr: bool,
    nowait: bool,
    buffer: Option<BufferId>,
}

pub enum KeyAction {
    Command(String),
    Lua(String),
    Rust(Box<dyn Fn(&mut Editor) + Send + Sync>),
    Keys(Vec<KeyEvent>),
    FeedKeys,
}

pub struct KeymapResolver<'a> {
    tree: &'a KeymapTree,
    state: ResolverState,
    buffer: BufferId,
    mode: Mode,
}

enum ResolverState {
    Idle,
    Collecting { 
        node: &'a KeymapNode, 
        keys: Vec<KeyEvent>,
        timer: Option<TimerId>,
    },
}
```

---

## 4. IMPLEMENTATION STRATEGY

### Phase 1: Foundation (Weeks 1-2)
1. `yvim_rope` — Immutable rope with O(log n) operations
2. `yvim_terminal` — Raw terminal: escape sequences, input parsing, output flushing
3. `yvim_event_loop` — Async event loop with timers, signals, I/O multiplexing
4. `yvim_renderer` — Double-buffered grid renderer with damage tracking
5. `yvim_buffer` — Buffer management atop rope

### Phase 2: Vim Engine (Weeks 3-4)
6. `yvim_vim_engine` — Modal state machine
7. `yvim_vim_motions` — All motions (char, word, line, screen, search, text objects)
8. `yvim_vim_operators` — All operators (change, delete, yank, format, etc.)
9. `yvim_vim_registers` — Full register system
10. `yvim_vim_marks` — Local and global marks
11. `yvim_vim_jumplist` — Jump list
12. `yvim_vim_undo` — Undo tree with persistent undo
13. `yvim_vim_search` — Search with regex
14. `yvim_vim_macros` — Macro recording/playback

### Phase 3: UI Framework (Weeks 5-6)
15. `yvim_ui` — Window management, layout tree, float windows
16. `yvim_ui_statusline` — Status line and winbar
17. `yvim_ui_bufferline` — Buffer tabs
18. `yvim_ui_notify` — Notification system
19. `yvim_ui_popup` — Dialogs and popups
20. `yvim_ui_menu` — Input/select/confirm dialogs

### Phase 4: Advanced Features (Weeks 7-8)
21. `yvim_ui_tree` — File tree with oil.nvim mode
22. `yvim_ui_picker` — Fuzzy finder with fzf algorithm
23. `yvim_ui_which_key` — Key hint popup
24. `yvim_ui_terminal` — Terminal emulator with VT parser
25. `yvim_ui_dashboard` — Startup screen

### Phase 5: Language Support (Weeks 9-10)
26. `yvim_syntax` — Syntax highlighting
27. `yvim_treesitter` — Tree-sitter integration
28. `yvim_lsp` — LSP client
29. `yvim_lsp_types` — LSP type definitions
30. `yvim_completion` — Completion engine
31. `yvim_snippets` — Snippet engine

### Phase 6: Integration (Weeks 11-12)
32. `yvim_git` — Git integration
33. `yvim_git_signs` — Inline git signs
34. `yvim_session` — Session management
35. `yvim_project` — Project management
36. `yvim_keymap` — Keymap DSL
37. `yvim_config` — Configuration system
38. `yvim_colors` — Color scheme engine
39. `yvim_api` — nvim-compatible API
40. `yvim_rpc` — MsgPack-RPC
41. `yvim_plugin` — Plugin system
42. `yvim_bin` — Main binary

---

## 5. CRITICAL DESIGN DECISIONS

### 5.1 Terminal I/O (From Scratch)
- Use raw `termios` on Unix, `SetConsoleMode` on Windows
- Parse input escape sequences via state machine (no crossterm)
- Output via direct `write()` with escape sequence generation
- Support: xterm-256color, tmux, screen, alacritty, kitty, iTerm2
- Kitty keyboard protocol for full key support
- Bracketed paste, focus events, mouse (SGR/UTF-8/X10)

### 5.2 Concurrency Model
- `rayon` for CPU-bound: syntax parsing, fuzzy scoring, git operations
- `tokio` for I/O-bound: LSP, file I/O, network
- Lock-free queues (crossbeam) for event passing
- `parking_lot` for fast mutexes where needed
- Per-buffer locking: readers-writer lock on rope
- Thread pools: render thread, LSP thread pool, plugin thread pool

### 5.3 Rendering
- Damage-tracked double buffer: only redraw changed cells
- Incremental: cursor movement = 1 cell update, not full redraw
- Batched output: collect all changes, flush once per frame
- VSync-aware: cap at display refresh rate
- Scroll optimization: use terminal scroll regions when possible
- Unicode width: proper East Asian width, emoji, ZWJ sequences

### 5.4 Memory Model
- Rope uses copy-on-write Arc nodes
- Buffer changes produce new rope, old rope garbage-collected
- Undo tree stores deltas, not full copies
- Large files: memory-mapped I/O with chunked rope loading
- Arena allocators for temporary render data
- Object pools for Cell allocations

### 5.5 Error Handling
- `thiserror` for library errors
- `eyre` for application errors
- Graceful degradation: LSP disconnect → fallback to syntax
- Non-fatal errors: show notification, don't crash
- Recovery: auto-save on panic, crash reporter
