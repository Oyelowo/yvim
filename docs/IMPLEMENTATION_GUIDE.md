# YVIM Implementation Guide

> Last updated: 2026-06-15
>
> This guide contains reusable patterns, code samples, and design notes for completing yvim crates.
> It is meant to be consulted alongside `ARCHITECTURE.md` and `docs/CRATE_CHECKLIST.md`.

---

## 1. Design Principles

1. **Crate boundaries are layers.** Lower crates (`yvim_core`, `yvim_rope`, `yvim_buffer`) know nothing about UI. Higher crates depend downward only.
2. **Pure data + effects at edges.** Keep state machines pure; perform I/O in dedicated crates (`yvim_io`, `yvim_process`, `yvim_terminal`).
3. **Fail soft.** Use `thiserror` in libraries, `eyre` in the binary. Never panic on malformed input or missing optional dependencies.
4. **Test at boundaries.** Unit-test pure functions. Integration-test I/O boundaries with temp files / mock servers.
5. **Zero-cost abstractions.** Avoid allocation in hot paths (render loop, motion resolution, fuzzy scoring).

---

## 2. Common Patterns

### 2.1 ID Newtypes

```rust
// crates/yvim_core/src/buffer_id.rs
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BufferId(pub u64);

impl BufferId {
    pub const fn new(id: u64) -> Self { Self(id) }
}
```

Why: prevents mixing `BufferId`, `WindowId`, etc., at compile time.

---

### 2.2 Error Enum with `thiserror`

```rust
// crates/example_crate/src/error.rs
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CrateError {
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("rope error: {0}")]
    Rope(#[from] yvim_rope::RopeError),
}
```

---

### 2.3 Result Type Alias

```rust
pub type Result<T, E = CrateError> = std::result::Result<T, E>;
```

Export in `lib.rs`:

```rust
pub mod error;
pub use error::{CrateError, Result};
```

---

### 2.4 Pure State Machine

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Idle,
    Collecting { node: NodeRef, keys: Vec<KeyEvent> },
}

impl State {
    pub fn handle(&self, key: KeyEvent) -> (Self, Option<Action>) {
        match self {
            State::Idle => (State::Collecting { node: root(), keys: vec![key] }, None),
            State::Collecting { node, keys } => {
                // ... resolve
            }
        }
    }
}
```

---

### 2.5 Builder Pattern for Complex Structs

```rust
pub struct HighlightStyle {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub attrs: CellAttributes,
}

impl HighlightStyle {
    pub fn new() -> Self { Self { fg: None, bg: None, attrs: CellAttributes::empty() } }
    pub fn fg(mut self, c: Color) -> Self { self.fg = Some(c); self }
    pub fn bg(mut self, c: Color) -> Self { self.bg = Some(c); self }
    pub fn bold(mut self) -> Self { self.attrs |= CellAttributes::BOLD; self }
}
```

---

## 3. Rope Usage Patterns

### 3.1 Basic Buffer Edit

```rust
use yvim_rope::Rope;

let rope = Rope::from_str("hello world");
let rope = rope.insert(5, ",");
assert_eq!(rope.to_string(), "hello, world");
```

### 3.2 Line-Centric Access

```rust
let line = rope.line(0);
let start = rope.line_to_char(0);
let (line, col) = rope.char_to_line_col(7);
```

### 3.3 Batch Edits (planned)

```rust
use yvim_rope::{Rope, Edit};

let edits = vec![
    Edit::insert(5, ","),
    Edit::delete(11..12),
];
let rope = rope.apply_edits(&edits)?;
```

---

## 4. Terminal I/O Patterns

### 4.1 Enabling Raw Mode

```rust
use yvim_terminal::Terminal;

let mut term = Terminal::new()?;
term.enter_raw_mode()?;
term.enable_mouse()?;
term.enable_bracketed_paste()?;
term.enable_focus_events()?;
// ...
term.leave_raw_mode()?;
```

### 4.2 Reading Events

```rust
loop {
    match term.read_event()? {
        InputEvent::Key(key) => handle_key(key),
        InputEvent::Mouse(mouse) => handle_mouse(mouse),
        InputEvent::Paste(text) => handle_paste(text),
        InputEvent::FocusGained => redraw(),
        InputEvent::Resize { width, height } => resize(width, height),
        _ => {}
    }
}
```

### 4.3 Rendering a Frame

```rust
use yvim_renderer::{Grid, RenderBatch, render_grid_diff};

let mut grid = Grid::new(width, height);
// ... draw into grid ...

let mut batch = RenderBatch::new();
render_grid_diff(&grid, &prev_grid, &mut batch);
term.write_all(batch.as_bytes())?;
term.flush()?;
std::mem::swap(&mut grid, &mut prev_grid);
```

---

## 5. Vim Engine Patterns

### 5.1 Motion Context

```rust
pub struct MotionContext<'a> {
    pub buffer: &'a Buffer,
    pub cursor: CursorPosition,
    pub count: usize,
    pub visual: Option<VisualSelection>,
}

pub fn motion_w(ctx: &MotionContext) -> MotionRange { /* ... */ }
```

### 5.2 Operator Context

```rust
pub struct OperatorContext<'a> {
    pub buffer: &'a mut Buffer,
    pub registers: &'a mut RegisterManager,
    pub undo_tree: &'a mut UndoTree,
    pub cursor: CursorPosition,
}

pub fn op_delete(ctx: &mut OperatorContext, range: MotionRange) -> OperatorResult { /* ... */ }
```

### 5.3 Composition Flow

```rust
// In normal-mode input handler:
let count = parse_count(&keys).unwrap_or(1);
let register = parse_register(&keys);
let operator = parse_operator(&keys)?;
let motion = parse_motion(&ctx, &keys)?;
let range = motion.resolve(ctx.with_count(count))?;
operator.execute(ctx, range)?;
```

---

## 6. UI Patterns

### 6.1 Window Layout Tree

```rust
pub enum LayoutNode {
    Leaf(WindowId),
    Split { direction: SplitDirection, ratio: f64, left: Box<LayoutNode>, right: Box<LayoutNode> },
}

impl LayoutNode {
    pub fn iter_windows(&self) -> impl Iterator<Item = WindowId> + '_ { /* ... */ }
    pub fn split(&mut self, target: WindowId, direction: SplitDirection) -> WindowId { /* ... */ }
}
```

### 6.2 Rendering a Statusline

```rust
let segments = statusline.render(width);
for seg in segments {
    grid.put_str(row, col, &seg.text, seg.style);
    col += seg.width;
}
```

### 6.3 Floating Window Placement

```rust
let popup = Popup::new()
    .position(PopupPosition::Cursor { row, col })
    .size(PopupSize::Fixed { width: 40, height: 10 })
    .border(BorderStyle::Rounded);
```

---

## 7. Testing Patterns

### 7.1 Headless Editor Harness

```rust
#[cfg(test)]
mod harness {
    use super::*;

    pub struct TestEditor {
        pub buffer: Buffer,
        pub state: VimState,
        pub registers: RegisterManager,
    }

    impl TestEditor {
        pub fn feed(&mut self, keys: &str) -> Result<()> { /* ... */ }
        pub fn text(&self) -> String { self.buffer.to_string() }
        pub fn cursor(&self) -> CursorPosition { /* ... */ }
    }
}
```

### 7.2 Property-Based Test (Rope)

```rust
#[test]
fn rope_edit_sequence_matches_string() {
    // Use arbitrary sequences of inserts/deletes and compare to String.
}
```

### 7.3 Snapshot Test for Rendering

```rust
#[test]
fn statusline_render_snapshot() {
    let mut grid = Grid::new(80, 1);
    render_statusline(&mut grid, &state);
    let lines = grid.to_lines();
    insta::assert_snapshot!(lines[0]);
}
```

---

## 8. Checklist for Adding a New Feature

1. Define the public API in the appropriate crate.
2. Add the implementation with `tracing` spans for non-trivial operations.
3. Add unit tests covering happy path + edge cases.
4. Add an integration test if the feature crosses crate boundaries.
5. Update `docs/CRATE_CHECKLIST.md` status.
6. Run `cargo fmt`, `cargo clippy --workspace -- -D warnings`, `cargo test --workspace`.
7. If the feature changes user-visible behavior, update `docs/` or `ARCHITECTURE.md`.

---

## 9. Performance Notes

- **Render loop**: aim for <16ms frame time. Use damage tracking; avoid full redraws.
- **Rope**: leaf size target 512-4096 bytes. Rebalance on edit.
- **Fuzzy scoring**: parallelize over chunks with `rayon`; reuse allocation buffers.
- **LSP**: cancel stale requests; don't block UI on synchronous requests.
- **File watcher**: debounce events; avoid rescanning entire tree.

---

## 10. Security & Safety

- Validate all external input: escape sequences, Lua config, LSP messages, file paths.
- Avoid `unsafe` unless absolutely necessary; document invariants.
- Sandboxed Lua/plugins: restrict file system access, disable dangerous modules.
- Clipboard access requires explicit provider; never execute shell commands from config without validation.
