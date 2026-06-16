# Agent Notes for YVIM

> This file contains conventions and guidance for agents working on the yvim codebase.

## Project Overview

YVIM is a Rust workspace building a world-class terminal editor from scratch.
- No dependencies on `ratatui`, `crossterm`, or similar TUI frameworks.
- Custom terminal I/O, renderer, event loop, and Vim engine.
- 50+ crates organized by layer (foundation, Vim engine, UI, language tooling, integration).

## Build & Test

```bash
# Quick check
cargo check --workspace

# Full validation (used by CI)
./scripts/ci.sh

# Test a single crate
cargo test -p yvim_rope

# Format
cargo fmt

# Clippy
cargo clippy --workspace -- -D warnings
```

## Architecture Docs

- `ARCHITECTURE.md` — high-level design, data structures, feature checklist.
- `docs/CRATE_CHECKLIST.md` — exhaustive per-crate completion checklist.
- `docs/FILETREE.md` — exhaustive file tree.
- `docs/IMPLEMENTATION_GUIDE.md` — reusable patterns and code samples.
- `docs/SPECS_AND_STANDARDS.md` — vendored specs and external references.
- `docs/specs/` — local copies of JSON-RPC 2.0, LSP 3.17/3.18, XTerm control sequences.

## Crate Dependencies

- Lower crates must not depend on higher crates.
- Allowed dependencies generally flow:
  - `yvim_core` → everyone
  - `yvim_rope` → `yvim_buffer`
  - `yvim_buffer` → Vim engine, UI, LSP, etc.
  - `yvim_vim_*` → `yvim_vim_engine` → `yvim_bin`
  - `yvim_ui_*` → `yvim_ui` → `yvim_bin`
- Avoid dead dependencies; remove unused crate references from `Cargo.toml`.

## Code Style

- Rust 2024 edition, `rust-version = "1.85"`.
- Use `thiserror` for library errors, `eyre` for the binary.
- Use `tracing` for logging/spans.
- Prefer pure data structures and state machines; perform I/O at crate boundaries.
- Keep public APIs minimal and stable; re-export from `lib.rs`.
- Add inline unit tests and integration tests for every public feature.

## Testing Conventions

- Unit tests live in the same file under `#[cfg(test)]` or in `src/*/tests.rs`.
- Use temp files/directories for I/O tests (`tempfile` crate).
- Mock external processes and LSP servers where possible.
- Add property-based tests for foundational data structures (`yvim_rope` uses `quickcheck`).
- Criterion benchmarks live in `crates/<crate>/benches/`.

## When Adding a Feature

1. Update the appropriate crate.
2. Add/update tests.
3. Update `docs/CRATE_CHECKLIST.md` status.
4. Run `./scripts/ci.sh` (or the equivalent commands).
5. If behavior is user-visible, update `ARCHITECTURE.md` or other `docs/`.

## Common Patterns

- ID newtypes: `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub struct BufferId(pub u64);`
- Result alias: `pub type Result<T, E = CrateError> = std::result::Result<T, E>;`
- Builder pattern for complex structs (`HighlightStyle`, `KeymapOptions`).
- Motion functions take `&MotionContext` and return `MotionRange`.
- Operator functions take `&mut OperatorContext` and return `OperatorResult`.

## Recently Completed / Hardened

All workspace crates have been through a battle-testing pass:

- Added unit and `quickcheck` property tests to every crate.
- Fixed genuine bugs discovered during testing (see individual crate histories).
- Hardened edge cases in parsing, state machines, I/O, UI layout/rendering,
  Vim motions/operators/registers/marks/jumplist/undo/search/macros/ex,
  LSP types/client, completion, snippets, git, project detection, RPC,
  event loop, clipboard, terminal, renderer, and the main `Editor` binary.
- `yvim_core` has exhaustive serde round-trip tests and `CellAttributes`
  property tests.
- `yvim_bin` (the `yvim` binary) now has headless tests for commands,
  rendering, LSP glue, search, marks, syntax, and undo in addition to the
  existing motion/operator harness.
- `cargo check --workspace` and `cargo clippy --workspace -- -D warnings` are
  clean. The full `cargo test --workspace` run is slow because of property
  tests, real git/fs I/O, and file-watcher tests; run it in the background or
  with `-- --test-threads=1` when validating.

## Large Remaining Gaps

These are known architectural tasks that require substantial design work:

- Real Lua 5.1/LuaJIT runtime for `yvim_config`.
- Real tree-sitter grammars for `yvim_treesitter`.
- Real plugin runtimes (Lua/WASM/native) for `yvim_plugin`.
- Full nvim-compatible API + MsgPack-RPC for `yvim_api` / `yvim_rpc`.
- UI rendering integration (widgets actually drawing to `yvim_renderer::Grid`).
- PTY support and full terminal emulation in `yvim_ui_terminal`.

Before starting any of these, read the relevant spec files in `docs/specs/` and update `docs/CRATE_CHECKLIST.md` with the plan.
