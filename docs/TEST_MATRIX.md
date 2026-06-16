# Minimal Robust Test Matrix: yvim Core

> Focus: bugs **not** caught by happy-path tests.  
> Organized by failure mode, not feature. Each row is one test that should exist.

---

## 1. Pending Keys & Key-Buffer State Machine

| # | Bug Pattern | Test Case | Expected | Risk |
|---|-------------|-----------|----------|------|
| 1.1 | **Orphaned prefix** | Press `g` then `x` (unknown `g`-subcommand) | `g` discarded, `x` processed as normal command (if valid) or beeps; buffer empty after | High — current code clears keys and ignores the subsequent key entirely |
| 1.2 | **Insert-escape false positive** | In Insert mode type `j` then `a` (not `j`/`k`) | Buffer contains `"ja"`; cursor at col+2 | High — `j` must not be swallowed |
| 1.3 | **Insert-escape double-j** | In Insert mode type `j` then `j` | Prior `j` deleted, mode = Normal, buffer unchanged | Medium |
| 1.4 | **Count + prefix interleaving** | `12g` then `g` | Jumps to line 12 (count 12 + `gg`) | High — count may be lost when `g` is pushed to buffer |
| 1.5 | **Register + operator + text-object stack** | `"a` `d` `i` `w` | Deletes inner word into register `a`; all pending state cleared | High — multi-layer pending state is easy to leak |
| 1.6 | **Register prefix alone then Escape** | `"` then `<Esc>` | Register prefix discarded, return to Normal, no register selected | Medium — dangling register state |
| 1.7 | **Operator-pending → find → cancellation** | `d` `f` then `<Esc>` | Operator cancelled, no deletion, cursor unchanged | Medium — `find_pending` may leak |
| 1.8 | **Operator-pending → text-object → invalid char** | `d` `i` `z` | Operator cancelled; `z` processed as normal command (or beep) | High — `text_object_pending` may leak or `z` is swallowed |
| 1.9 | **Macro record prefix then invalid** | `q` then `<Esc>` | Recording not started, `q` discarded | Medium — may leave recorder in bad state |
| 1.10 | **KeymapTree timeout (when wired)** | Press `<leader>` (tree mapped), wait 600 ms, press `w` | Timeout fires, `w` processed as normal `w` motion | Medium — tree exists but is not in hot path yet |
| 1.11 | **Pending buffer growth bound** | Feed 10 000 unmatched prefix keys (`g` repeated) | Buffer capped or discarded; no unbounded memory growth | Low — `VecDeque` grows unbounded in current code |
| 1.12 | **Showcmd desync** | `12` `d` `i` `w` | `showcmd` displays `"12diw"` then clears after execution | Medium — UI state may drift from key_buffer |

---

## 2. Operator-Repeat (Dot Command)

| # | Bug Pattern | Test Case | Expected | Risk |
|---|-------------|-----------|----------|------|
| 2.1 | **Dot repeats on recorded range, not relative motion** | Buffer: `foo bar`; cursor on `foo`. `dw` → cursor moves to start of line 2. `.` | Deletes word at *new* cursor position (line 2) | **Critical** — current implementation stores absolute `MotionRange` from first execution |
| 2.2 | **Dot after undo** | `dw` → `u` → `.` | Repeats `dw` at current cursor position | High — undo may clear or corrupt `last_action` |
| 2.3 | **Dot with preceding count** | `dw` → move → `3.` | Deletes 3 words at cursor (count 3 + last motion) | High — count is not composed with stored action |
| 2.4 | **Dot of insert with backspace at line start** | Insert `"ab"`, backspace ×2, type `"xy"`, `<Esc>`. Move to line 2 col 0. `.` | Line 2 now starts with `"xy"`; no panic on backspace at col 0 | High — `Backspace` action at boundary may underflow |
| 2.5 | **Dot of insert with newline at EOF** | Append newline + `"x"` at last line, `<Esc>`. `.` | New line created after current last line; no panic | Medium — newline insertion past `line_count` |
| 2.6 | **Dot across buffer switch** | Buffer A: `dw`. Switch to Buffer B. `.` | Applies to Buffer B at its cursor | Medium — `last_action` is global to Editor, but buffer-specific state may leak |
| 2.7 | **Dot of line-wise operator (`dd`)** | `dd` on line 1. Move to line 3. `.` | Deletes line 3, not line 1 | High — same absolute-range bug as 2.1 |
| 2.8 | **Dot of `cc`** | `cc` + type `"hi"` + `<Esc>`. Move down. `.` | Replaces entire current line with `"hi"` | High — `cc` is operator + insert combo; insert log must be preserved |
| 2.9 | **Nested dot inside macro** | Record macro `qq dw . q`. Play `@q`. | Macro deletes word, then dot repeats *that* `dw` at new position | Medium — `last_action` overwritten by macro playback |
| 2.10 | **Dot of visual-mode operator** | Visual select `viw` then `d`. Move. `.` | Repeats `d` on the text-object at the new cursor | Medium — visual + text-object recording may store wrong range |
| 2.11 | **Dot ignores stored register** | `"a` `dw`. `.` | Uses the *same* register `a`, not default register | Medium — `last_action` does not capture register |
| 2.12 | **Dot after yank should not repeat** | `yw` → `.` | Yank is non-mutating; dot should be a no-op or repeat last *mutating* action | Low — current code excludes yank from `last_action`, which is correct, but verify |

---

## 3. Text-Objects

| # | Bug Pattern | Test Case | Expected | Risk |
|---|-------------|-----------|----------|------|
| 3.1 | **Cursor on opening bracket** | `({ foo })`, cursor on `(`. `di(` | Deletes `"foo"` (inner of inner parens) | High — bracket scan may start after cursor and miss the opener |
| 3.2 | **Cursor on closing bracket** | `({ foo })`, cursor on `)`. `di(` | Deletes `"foo"` | High — backward scan must include cursor position |
| 3.3 | **Empty quotes** | `foo "" bar`, cursor inside `""`. `di"` | Deletes nothing (empty range); cursor unchanged | High — forward scan from opener may return opener+1 = closer, yielding negative/zero width |
| 3.4 | **Nested same-type brackets** | `((a)(b))`, cursor on inner `(`. `di(` | Deletes `"a"` or `"b"` (innermost) | High — depth tracking must start at cursor, not from file start |
| 3.5 | **Unmatched opening bracket** | `(foo`, cursor inside. `di(` | Graceful no-op or selects to EOF; **no panic** | Critical — forward scan may loop forever or index out of bounds |
| 3.6 | **Unmatched closing bracket** | `foo)`, cursor on `)`. `di(` | Graceful no-op; **no panic** | Critical — backward scan may underflow |
| 3.7 | **Escaped quotes inside quotes** | `"say \"hello\""`, cursor inside. `di"` | Deletes `say \"hello\"` (inner content) | High — escape check `chars[i-1] != '\\'` may mis-handle consecutive backslashes |
| 3.8 | **Multibyte inside text-object** | `"héllo wörld"`, cursor inside. `di"` | Deletes `"héllo wörld"` (byte/char index mismatch) | High — motion code uses byte indices but display may use char indices |
| 3.9 | **Tag with attributes** | `<div class="x">text</div>`, cursor on text. `dit` | Deletes `"text"` | Medium — tag parser may choke on `>` inside attributes |
| 3.10 | **Self-closing tag** | `<br/>`, cursor on tag. `dit` | Graceful no-op; **no panic** | Medium — forward scan for `</br>` will fail |
| 3.11 | **Paragraph with consecutive blanks** | `a\n\n\n\nb`, cursor on second blank. `dip` | Selects block between first and last blank line | Medium — boundary logic may collapse consecutive empties incorrectly |
| 3.12 | **Sentence with abbreviation** | `"Mr. Smith went. Next."`, cursor on `Smith`. `dis` | Deletes `"Smith went."` or `"Mr. Smith went."` (acceptable heuristic) | Low — sentence boundary is heuristic-dependent |
| 3.13 | **Word object at EOF** | Buffer: `"abc"` (single line, no newline). `daw` on `abc` | Deletes `"abc"` and any trailing whitespace (none); buffer may become empty | Medium — `a-w` trailing-whitespace logic may index past end |
| 3.14 | **Line object `il` on empty line** | Buffer: `\n\n`, cursor on line 2. `dil` | Deletes line 2 content (already empty); leaves single newline | Medium — `il` may panic on empty string line |

---

## 4. Explorer / Oil

| # | Bug Pattern | Test Case | Expected | Risk |
|---|-------------|-----------|----------|------|
| 4.1 | **Rename collision** | Oil buffer: rename `a.txt` → `b.txt` where `b.txt` already exists | `apply_oil_changes` returns `Err` or prompts; **no silent overwrite** | Critical — current code calls `fs::rename` without existence check |
| 4.2 | **Path traversal via rename** | Oil buffer: rename `a.txt` → `../outside.txt` | Rejected or contained to Oil root; **no filesystem escape** | Critical — `apply_oil_changes` uses `PathBuf::join` which follows `..` |
| 4.3 | **Absolute path injection** | Oil buffer: rename `a.txt` → `/etc/passwd` | Rejected; **no filesystem escape** | Critical — same as 4.2 |
| 4.4 | **Oil `:e!` discard** | Enter Oil, edit buffer, `:e!` | Oil state discarded or resynced; subsequent `:w` does **not** apply stale renames | High — `oil_buffer` may diverge from actual tree state |
| 4.5 | **Oil write after external deletion** | Enter Oil, externally delete `a.txt`, then `:w` in Oil | Graceful error for missing file; other renames still applied | Medium — `fs::rename` on missing source will error, but may abort entire batch |
| 4.6 | **Oil with deleted line** | In Oil buffer, delete a line (remove entry), then `:w` | Entry ignored (no rename attempted) or prompt for deletion confirmation | Medium — current code iterates lines and compares to `oil_original_paths`; deleted line has no mapping |
| 4.7 | **Oil hidden-files toggle** | `:Oil` in dir with `.gitignore`. Toggle hidden on, rename a hidden file, `:w` | Hidden file renamed correctly; tree refresh respects new visibility | Low — `show_hidden` may desync from `oil_mode` rebuild |
| 4.8 | **Oil symlink rename** | Oil on dir containing symlink `link → target`. Rename `link` to `newlink` | Renames the symlink itself, not the target | Low — `fs::rename` on symlinks is platform-dependent |
| 4.9 | **Oil empty directory** | `:Oil` on empty dir | Buffer shows header only; `:w` is no-op; no panic | Medium — empty `oil_buffer` may cause render issues |
| 4.10 | **Oil count + command** | `5:Oil` (invalid count with command) | Count ignored or error; Oil opens normally | Low — ex parser may mis-handle numeric prefix on non-range command |

---

## 5. Cross-Cutting Integration Tests (crate `yvim/tests/`)

These require driving the `Editor` struct or a headless harness.

| # | Scenario | Why it catches bugs |
|---|----------|-------------------|
| 5.1 | `ci"` inside nested brackets with cursor on quote char | Tests interaction between text-object delimiter detection and operator-pending state cleanup |
| 5.2 | `d3fx` across lines where `x` does not exist | Tests find-motion failure path inside operator; operator must cancel, cursor stay, no partial deletion |
| 5.3 | Record macro `qq` → `diw` → `j` → `.` → `q`, then `@@` | Tests macro + dot + text-object + cross-line motion; `last_action` must survive macro boundaries |
| 5.4 | `"a` `yiw` → `dd` → `.` | Dot should repeat `dd`, not `yiw`; yank must not overwrite `last_action` |
| 5.5 | Visual mode `vi(` → `o` (swap anchor) → `d` | Selection normalization after anchor swap; operator range must use visual endpoints correctly |
| 5.6 | `gUiw` on multibyte word `«hello»` | Case operator must not split graphemes; byte/char boundary alignment |
| 5.7 | `:Oil` → rename → `:w` → `:e!` → `:w` again | Second `:w` must not re-apply already-applied renames (idempotency) |
| 5.8 | Rapid key feed: `ggdG` on 10 000-line buffer | Stress-test operator on large range; undo grouping must not OOM |
| 5.9 | `i` → type `jk` (no insert-escape mapped) → `<Esc>` | Buffer contains `"jk"`; must not exit early |
| 5.10 | `r<Enter>` (replace with newline) then `.` | Replace operator is not insert; dot must repeat newline insertion correctly |

---

## 6. Terminal / PTY Integration (`yvim_process`, `yvim_ui_terminal`)

| # | Bug Pattern | Test Case | Expected | Risk |
|---|-------------|-----------|----------|------|
| 6.1 | **PTY spawn failure** | `TerminalEmulator::spawn_shell()` with a non-existent shell | Returns `Err`, no panic, emulator remains usable | Critical — shell path may be misconfigured |
| 6.2 | **Stdout forwarding** | Spawn `echo hello`, read stdout until process exits | Emulator visible lines contain `"hello"` | High — parser may drop trailing bytes without newline |
| 6.3 | **Input forwarding** | Spawn `cat`, send `"hello\n"`, read stdout | Output contains `"hello"` | High — PTY write/flush must not block or truncate |
| 6.4 | **Resize propagates to PTY** | Spawn `stty size`, resize emulator, send input | `stty` reports the new dimensions | Medium — `TIOCSWINSZ` not called or wrong size |
| 6.5 | **Alternate screen isolation** | Run a command that uses `tput smcup`, print text, then `tput rmcup` | Primary screen content unchanged after returning | Medium — alternate/primary screen state leaks |
| 6.6 | **Scroll region bounds** | Set scroll region, print inside/outside region | Only region rows scroll; cursor stays in bounds | High — off-by-one in region math |
| 6.7 | **Parser recovery from garbage** | Feed random bytes followed by valid cursor move | No panic; subsequent valid sequences apply | High — malformed input must not break state machine |
| 6.8 | **Manager unique IDs** | Create many terminals rapidly | All IDs unique, close removes correct terminal | Medium — id counter or map corruption |
| 6.9 | **Terminal escape from any mode** | From Insert/Visual/Command mode press `C-\ C-n` | Mode returns to Normal | High — escape must be global, not mode-specific |
| 6.10 | **Bracketed paste awareness** | Shell enables bracketed paste (`?2004h`) | Emulator sets `bracketed_paste` flag; subsequent paste wraps in bracket sequences | Low — UI paste integration not wired yet |

## Recommended Implementation Order

1. **Text-object boundary tests** (3.1–3.6, 3.8) — cheapest to add to `yvim_vim_motions/src/text_object.rs` `#[cfg(test)]`; prevent panics.
2. **Dot-command range bug** (2.1, 2.7) — requires changing `LastAction::Operator` to store the *motion* (or text-object key + inner flag) plus count, not `MotionRange`. Add tests in `yvim_bin/src/main.rs` or extract a testable action-player module.
3. **Pending-key cancellation** (1.1, 1.2, 1.8) — integration-level; drive `handle_key` with a mock UI.
4. **Oil security tests** (4.1–4.4) — filesystem tests using `temp_dir`; critical for data safety.
5. **Cross-cutting macros** (5.3, 5.4) — once a headless `Editor` harness exists.

---

## Appendix: Harness Sketch (for integration tests)

```rust
// yvim/tests/harness.rs
pub struct TestHarness {
    editor: Editor,
    ui: MockUi,   // captures draw calls, status messages
}

impl TestHarness {
    pub fn feed_keys(&mut self, keys: &str) { /* parse "ci\"" into KeyEvents */ }
    pub fn buffer_text(&self) -> String { /* rope to string */ }
    pub fn cursor(&self) -> (usize, usize) { /* line, col */ }
    pub fn mode(&self) -> Mode { self.editor.vim.mode }
    pub fn last_message(&self) -> Option<String> { self.ui.last_status }
}
```

Use `tempfile::TempDir` for Oil tests and `std::fs` assertions for rename outcomes.
