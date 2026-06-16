# Vendored Specs & Standards

> Last updated: 2026-06-15
>
> This document indexes the authoritative specifications and standards vendored under `docs/specs/`.
> Vendoring them locally makes it easy to reference, verify, and check behavior without relying on network access.

---

## Vendored Files

| Spec | File | Source | Purpose in yvim |
|------|------|--------|-----------------|
| JSON-RPC 2.0 | `docs/specs/jsonrpc_2.0_spec.md` | https://www.jsonrpc.org/specification | Base RPC format used by LSP and `yvim_rpc` |
| LSP 3.17 | `docs/specs/lsp_3.17_spec.md` | https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/ | Stable LSP target for `yvim_lsp` / `yvim_lsp_types` |
| LSP 3.18 | `docs/specs/lsp_3.18_spec.md` | https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.18/specification.md | Upcoming LSP features roadmap |
| XTerm Control Sequences | `docs/specs/xterm_ctlseqs.txt` | https://invisible-island.net/xterm/ctlseqs/ctlseqs.txt | Terminal I/O and escape sequences for `yvim_terminal` / `yvim_renderer` |

---

## External References (Not Vendored)

These are too large or dynamic to vendor, but are authoritative:

| Topic | Reference | Relevant Crate |
|-------|-----------|----------------|
| ECMA-48 / ANSI X3.64 | https://www.ecma-international.org/publications-and-standards/standards/ecma-48/ | `yvim_terminal`, `yvim_renderer` |
| Kitty Keyboard Protocol | https://sw.kovidgoyal.net/kitty/keyboard-protocol/ | `yvim_terminal` |
| SGR Mouse / X10 mouse | XTerm ctlseqs section "Mouse Tracking" | `yvim_terminal` |
| Unicode Line Breaking | https://www.unicode.org/reports/tr14/ | `yvim_renderer` |
| Unicode Text Segmentation | https://www.unicode.org/reports/tr29/ | `yvim_rope`, `yvim_renderer` |
| Vim Motion Reference | `:help motion.txt` in Neovim/Vim | `yvim_vim_motions` |
| Vim Text Objects | `:help text-objects` | `yvim_vim_motions` |
| Vim Registers | `:help registers` | `yvim_vim_registers` |
| Vim Undo | `:help undo-tree` | `yvim_vim_undo` |
| Tree-sitter API | https://tree-sitter.github.io/tree-sitter/ | `yvim_treesitter` |
| VSCode Snippets | https://code.visualstudio.com/docs/editor/userdefinedsnippets | `yvim_snippets` |
| Git CLI docs | https://git-scm.com/docs | `yvim_git`, `yvim_git_signs` |

---

## Key Behaviors to Verify Against Specs

### JSON-RPC 2.0

- Request object MUST contain `jsonrpc: "2.0"`, `method`, and optionally `params`/`id`.
- Notification has no `id`; server MUST NOT reply.
- Response MUST contain either `result` or `error`, never both.
- Error codes `-32700` to `-32000` are reserved.
- Batch requests are supported by JSON-RPC but **NOT** by LSP base protocol.

Used in: `yvim_rpc`, `yvim_lsp`, `yvim_api`.

### LSP Base Protocol

- Messages use `Content-Length` header + `\r\n\r\n` + JSON-RPC body.
- Encoding defaults to `utf-8`; handle legacy `utf8` alias.
- Client MUST support `textDocument/didOpen`, `didChange`, `didClose`.
- Capabilities exchanged during `initialize`; server must not accept other requests before init.
- `$/` prefixed messages are implementation-dependent and may be ignored.

Used in: `yvim_lsp`, `yvim_lsp_types`.

### XTerm Control Sequences

- CSI sequences: `ESC [` + params (`;` separated) + final byte.
- SGR `m`: colors (`30-37`, `38;5;n`, `38;2;r;g;b`), attributes (`1` bold, `3` italic, `4` underline, etc.), `0` reset.
- Cursor: `CUP` (`H`), `CUU` (`A`), `CUD` (`B`), `CUF` (`C`), `CUB` (`D`).
- Erase: `ED` (`J`), `EL` (`K`).
- Modes: `DECSET` (`?...h`) / `DECRST` (`?...l`) for alternate screen, mouse, bracketed paste, focus events.
- Mouse: X10, X11, SGR (`1006`), UTF-8 (`1005`), pixel (`1016`).

Used in: `yvim_terminal`, `yvim_renderer`, `yvim_ui_terminal`.

### Kitty Keyboard Protocol

- Progressive enhancement flags: `1` (disambiguate escape codes), `2` (report alternate keys), `4` (report all key events), `8` (report associated text), `16` (report layout), `32` (report state).  
  We target at least flags `1 | 2 | 8`.
- Events: press `1`, release `2`, repeat `4`.
- Format: `CSI unicode-key-code:modifiers:event-type ; text-as-codepoints u`.

Used in: `yvim_terminal`.

---

## Updating Vendored Specs

To refresh a vendored spec, run from the repo root:

```bash
cd docs/specs
curl -sL -o jsonrpc_2.0_spec.md https://www.jsonrpc.org/specification
curl -sL -o lsp_3.17_spec.md https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/
curl -sL -o lsp_3.18_spec.md https://raw.githubusercontent.com/microsoft/language-server-protocol/gh-pages/_specifications/lsp/3.18/specification.md
curl -sL -o xterm_ctlseqs.txt https://invisible-island.net/xterm/ctlseqs/ctlseqs.txt
```

After updating, run a diff against the previous version and update `docs/CRATE_CHECKLIST.md` if the spec change affects implementation requirements.
