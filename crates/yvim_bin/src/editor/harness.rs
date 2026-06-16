//! Headless test harness for driving the editor with key sequences.
//!
//! This is the foundation for bulletproofing text editing: every reported
//! user-facing bug should be reproducible here as a failing test before it is
//! fixed.

use yvim_core::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// A fully wired editor instance with a single window/buffer, ready to receive
/// simulated key input.
pub struct TestHarness {
    pub editor: crate::editor::Editor,
    pub vim: yvim_vim_engine::VimState,
    pub ui: yvim_ui::UIManager,
}

impl TestHarness {
    /// Create a new harness with a single buffer containing `text`.
    pub fn new(text: &str) -> Self {
        let mut editor = crate::editor::Editor::new();
        let mut buf = yvim_buffer::Buffer::new(1);
        buf.set_text(text);
        editor.buffers.push(buf);

        let mut ui = yvim_ui::UIManager::new();
        {
            let tab = ui.current_tab_mut();
            let win = tab.current_window_mut();
            win.buffer_id = 1;
        }
        editor.refresh_syntax(1);

        Self {
            editor,
            vim: yvim_vim_engine::VimState::new(),
            ui,
        }
    }

    /// Feed a key sequence to the editor.
    ///
    /// Supported syntax:
    /// - plain printable characters (`a`, `1`, `p`)
    /// - `<Esc>`, `<CR>`, `<BS>`, `<Tab>`, `<Space>`
    /// - `<C-x>` for control characters (`<C-c>`, `<C-w>`)
    /// - `<S-x>` for shifted characters (only affects modifier flag)
    /// - `<A-x>` for alt characters
    pub fn feed(&mut self, seq: &str) {
        let events = parse_keys(seq);
        for ev in events {
            self.editor.handle_key(ev, &mut self.vim, &mut self.ui);
        }
    }

    /// Return the full text of the active buffer.
    pub fn text(&self) -> String {
        let buffer_id = self.ui.current_tab().current_window().buffer_id;
        self.editor
            .buffers
            .iter()
            .find(|b| b.id == buffer_id)
            .map(|b| b.to_text())
            .unwrap_or_default()
    }

    /// Return the cursor position in the active window.
    pub fn cursor(&self) -> (usize, usize) {
        let win = self.ui.current_tab().current_window();
        (win.view.cursor.line, win.view.cursor.col)
    }

    /// Return the current mode.
    pub fn mode(&self) -> yvim_vim_engine::Mode {
        self.vim.mode
    }

    /// Return the current visual selection, if any.
    pub fn visual_selection(&self) -> Option<&yvim_vim_engine::VisualSelection> {
        self.vim.visual_selection.as_ref()
    }

    /// Return the contents of register `name`.
    ///
    /// Supports unnamed (`""`), numbered (`"0`..`"9`), named (`"a`..`"z`,
    /// `"A`..`"Z`), small-delete (`"-`), and read-only special registers such
    /// as `"/` and `":`.
    pub fn register(&self, name: char) -> Option<yvim_vim_registers::RegisterContent> {
        self.editor.registers.get(name)
    }

    /// Return the text representation of register `name`, or an empty string if
    /// the register does not exist.
    pub fn register_text(&self, name: char) -> String {
        self.register(name).map(|c| c.to_text()).unwrap_or_default()
    }

    /// Return the register type of register `name`, if it exists.
    pub fn register_type(&self, name: char) -> Option<yvim_vim_registers::RegisterType> {
        self.register(name).map(|c| c.reg_type)
    }
}

fn parse_keys(seq: &str) -> Vec<KeyEvent> {
    let mut events = Vec::new();
    let mut chars = seq.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            let mut token = String::new();
            let mut closed = false;
            while let Some(t) = chars.next() {
                if t == '>' {
                    closed = true;
                    break;
                }
                token.push(t);
            }
            if !closed {
                // Malformed token: treat literally.
                events.push(key_char('<'));
                for t in token.chars() {
                    events.push(key_char(t));
                }
                continue;
            }
            if let Some(ev) = parse_special(&token) {
                events.push(ev);
            }
        } else {
            events.push(key_char(c));
        }
    }
    events
}

fn key_char(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE, KeyEventKind::Press)
}

fn parse_special(token: &str) -> Option<KeyEvent> {
    match token {
        "Esc" => Some(KeyEvent::new(
            KeyCode::Escape,
            KeyModifiers::NONE,
            KeyEventKind::Press,
        )),
        "CR" | "Enter" => Some(KeyEvent::new(
            KeyCode::Enter,
            KeyModifiers::NONE,
            KeyEventKind::Press,
        )),
        "BS" | "Backspace" => Some(KeyEvent::new(
            KeyCode::Backspace,
            KeyModifiers::NONE,
            KeyEventKind::Press,
        )),
        "Tab" => Some(KeyEvent::new(
            KeyCode::Tab,
            KeyModifiers::NONE,
            KeyEventKind::Press,
        )),
        "Space" => Some(KeyEvent::new(
            KeyCode::Char(' '),
            KeyModifiers::NONE,
            KeyEventKind::Press,
        )),
        _ => {
            if let Some(rest) = token.strip_prefix("C-") {
                let c = rest.chars().next()?;
                let code = if c == '[' {
                    KeyCode::Char('[')
                } else if c == ']' {
                    KeyCode::Char(']')
                } else {
                    KeyCode::Char(c.to_ascii_lowercase())
                };
                Some(KeyEvent::new(
                    code,
                    KeyModifiers::CONTROL,
                    KeyEventKind::Press,
                ))
            } else if let Some(rest) = token.strip_prefix("S-") {
                let c = rest.chars().next()?;
                Some(KeyEvent::new(
                    KeyCode::Char(c),
                    KeyModifiers::SHIFT,
                    KeyEventKind::Press,
                ))
            } else if let Some(rest) = token.strip_prefix("A-") {
                let c = rest.chars().next()?;
                Some(KeyEvent::new(
                    KeyCode::Char(c),
                    KeyModifiers::ALT,
                    KeyEventKind::Press,
                ))
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn harness_yank_line_then_paste_below_middle() {
        let mut h = TestHarness::new("alpha\nbeta\ngamma");
        h.feed("yyjp"); // yank line, down, paste
        assert_eq!(h.text(), "alpha\nbeta\nalpha\ngamma");
        let (line, col) = h.cursor();
        assert_eq!(line, 2);
        assert_eq!(col, 0);
    }

    #[test]
    fn harness_yank_line_then_paste_below_last() {
        // This is the bug reported by the user: yanking a line and pasting
        // at the end of the file used to paste inline instead of on a new line.
        let mut h = TestHarness::new("alpha\nbeta\ngamma");
        h.feed("jyyjp"); // down to beta, yank line, down to gamma, paste
        assert_eq!(h.text(), "alpha\nbeta\ngamma\nbeta\n");
        let (line, col) = h.cursor();
        assert_eq!(line, 3);
        assert_eq!(col, 0);
    }

    #[test]
    fn harness_paste_before_inserts_on_current_line() {
        let mut h = TestHarness::new("hello world");
        h.feed("yiwP"); // yank inner word, paste before cursor
        assert_eq!(h.text(), "hellohello world");
        let (_line, col) = h.cursor();
        assert_eq!(col, 4, "cursor should land on last char of pasted 'hello'");
    }

    #[test]
    fn harness_paste_after_moves_cursor_to_end_of_pasted_text() {
        let mut h = TestHarness::new("hello world");
        h.feed("yiwep"); // yank inner word, end-of-word, paste after
        assert_eq!(h.text(), "hellohello world");
        // Cursor should be on the last character of the pasted word.
        let (_line, col) = h.cursor();
        assert_eq!(col, 9, "cursor should land on last char of pasted 'hello'");
    }

    #[test]
    fn harness_visual_selection_spans_word() {
        let mut h = TestHarness::new("hello world");
        h.feed("yiwwve");
        let sel = h.vim.visual_selection.as_ref().expect("selection");
        assert_eq!((sel.anchor_line, sel.anchor_col), (0, 6));
        assert_eq!((sel.cursor_line, sel.cursor_col), (0, 10));
    }

    #[test]
    fn harness_visual_paste_replaces_selection_charwise() {
        // yank "hello", visual-select "world", paste -> replace selection.
        let mut h = TestHarness::new("hello world");
        h.feed("yiwwvep");
        assert_eq!(h.text(), "hello hello");
        let (_line, col) = h.cursor();
        assert_eq!(col, 10, "cursor should land on last char of pasted 'hello'");
    }

    #[test]
    fn harness_cursor_on_multibyte_characters() {
        let mut h = TestHarness::new("日本語");
        h.feed("ll"); // move right twice across three grapheme clusters
        let (_line, col) = h.cursor();
        assert_eq!(col, 2, "cursor should be on third character index");
    }

    #[test]
    fn harness_delete_visual_selection() {
        let mut h = TestHarness::new("hello world");
        h.feed("ved");
        assert_eq!(h.text(), " world");
        let (_line, col) = h.cursor();
        assert_eq!(col, 0);
    }

    #[test]
    fn harness_paste_before_charwise_in_middle() {
        let mut h = TestHarness::new("hello world");
        h.feed("wyiwP");
        // Cursor is on 'w' at col 6; P pastes "world" before that position.
        assert_eq!(h.text(), "hello worldworld");
        let (_line, col) = h.cursor();
        assert_eq!(col, 10, "cursor should land on last char of pasted 'world'");
    }

    #[test]
    fn harness_delete_line_then_paste_recovers_it() {
        let mut h = TestHarness::new("alpha\nbeta\ngamma");
        h.feed("ddp");
        assert_eq!(h.text(), "beta\nalpha\ngamma");
        let (line, col) = h.cursor();
        assert_eq!(line, 1);
        assert_eq!(col, 0);
    }

    #[test]
    fn harness_visual_line_delete() {
        let mut h = TestHarness::new("alpha\nbeta\ngamma");
        h.feed("jVd");
        assert_eq!(h.text(), "alpha\ngamma");
        let (line, col) = h.cursor();
        assert_eq!(line, 1);
        assert_eq!(col, 0);
    }

    #[test]
    fn harness_paste_linewise_cursor_at_first_non_whitespace() {
        let mut h = TestHarness::new("    hello\nworld");
        h.feed("yyjp");
        assert_eq!(h.text(), "    hello\nworld\n    hello\n");
        let (line, col) = h.cursor();
        assert_eq!(line, 2);
        assert_eq!(col, 4, "cursor should land on first non-whitespace char");
    }

    #[test]
    fn harness_de_from_start_of_word_deletes_word() {
        let mut h = TestHarness::new("hello world");
        h.feed("de");
        assert_eq!(h.text(), " world");
    }

    #[test]
    fn harness_caret_moves_to_first_non_whitespace() {
        let mut h = TestHarness::new("    hello");
        h.feed("$^");
        let (_line, col) = h.cursor();
        assert_eq!(col, 4, "^ should move to first non-whitespace character");
    }

    #[test]
    fn harness_dw_from_start_of_word_deletes_word_and_space() {
        let mut h = TestHarness::new("hello world");
        h.feed("dw");
        assert_eq!(h.text(), "world");
        let (_line, col) = h.cursor();
        assert_eq!(col, 0);
    }

    #[test]
    fn harness_dw_from_whitespace_deletes_word() {
        // Cursor starts on the space before "world"; `dw` should remove the
        // whitespace and the following word.
        let mut h = TestHarness::new("hello world");
        h.feed("5ldw");
        assert_eq!(h.text(), "hello");
        let (_line, col) = h.cursor();
        assert_eq!(col, 4);
    }

    #[test]
    fn harness_dw_from_middle_of_word_deletes_to_next_word() {
        let mut h = TestHarness::new("hello world");
        h.feed("2ldw");
        assert_eq!(h.text(), "heworld");
        let (_line, col) = h.cursor();
        assert_eq!(col, 2);
    }

    #[test]
    fn harness_jj_escape_does_not_log_pending_j() {
        let mut h = TestHarness::new("hello");
        h.feed("ijj<Esc>");
        assert_eq!(h.text(), "hello", "jj escape should remove the pending j");
        assert!(
            h.editor.insert_log.is_empty(),
            "pending j must not remain in the insert log for `.` repeat"
        );
    }

    #[test]
    fn harness_bdelete_last_buffer_creates_empty_buffer() {
        let mut h = TestHarness::new("hello");
        h.feed(":bd<CR>");
        assert_eq!(h.text(), "");
        assert_eq!(h.cursor(), (0, 0));
    }

    #[test]
    fn harness_marks_lists_local_mark_for_current_buffer() {
        let mut h = TestHarness::new("hello world");
        h.feed("ma:marks<CR>");
        let msg = h
            .editor
            .message
            .as_ref()
            .expect(":marks should produce a message");
        assert!(
            msg.contains("a  1 col 1"),
            "local mark missing from :marks output: {msg}"
        );
    }

    #[test]
    fn harness_initial_mode_is_normal() {
        let h = TestHarness::new("hello");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Normal);
    }

    #[test]
    fn harness_mode_transitions() {
        let mut h = TestHarness::new("hello");
        h.feed("i");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Insert);
        h.feed("<Esc>");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Normal);
        h.feed("v");
        assert!(h.mode().is_visual());
        h.feed("<Esc>");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Normal);
        h.feed(":");
        assert!(h.mode().is_command_line());
        h.feed("<Esc>");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Normal);
    }

    #[test]
    fn harness_unnamed_register_after_yank() {
        let mut h = TestHarness::new("hello world");
        h.feed("yiw");
        assert_eq!(h.register_text('"'), "hello");
        assert_eq!(
            h.register_type('"'),
            Some(yvim_vim_registers::RegisterType::Charwise)
        );
    }

    #[test]
    fn harness_unnamed_register_after_delete() {
        let mut h = TestHarness::new("hello world");
        h.feed("dw");
        assert_eq!(h.register_text('"'), "hello ");
    }

    #[test]
    fn harness_named_register_yank_and_paste() {
        let mut h = TestHarness::new("hello world");
        h.feed("\"ayiw");
        assert_eq!(h.register_text('a'), "hello");
        h.feed("w\"ap");
        assert_eq!(h.text(), "hello whelloorld");
    }

    #[test]
    fn harness_named_register_append() {
        let mut h = TestHarness::new("one two");
        h.feed("\"ayiw");
        h.feed("w\"Ayiw");
        assert_eq!(h.register_text('a'), "onetwo");
    }

    #[test]
    fn harness_numbered_registers_after_yank_and_delete() {
        let mut h = TestHarness::new(
            "alpha
beta
gamma",
        );
        h.feed("yy");
        assert_eq!(h.register_text('0'), "alpha\n");
        h.feed("jdd");
        assert_eq!(h.register_text('1'), "beta\n");
    }
}

#[cfg(test)]
mod operator_motion_tests;

#[cfg(test)]
mod integration_tests;
