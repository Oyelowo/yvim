use super::*;

impl Editor {
    pub(crate) fn execute_command(
        &mut self,
        cmd: String,
        ui: &mut yvim_ui::UIManager,
        vim: &mut yvim_vim_engine::VimState,
    ) {
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        if parts.is_empty() {
            return;
        }
        match parts[0] {
            "w" | "write" => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let buffer_id = win.buffer_id;
                if let Some(tree) = self.oil_trees.get_mut(&buffer_id) {
                    if let Some(buf) = self.buffers.iter_mut().find(|b| b.id == buffer_id) {
                        tree.oil_buffer = buf.to_string().lines().map(|s| s.to_string()).collect();
                        tree.apply_oil_changes();
                        buf.dirty = false;
                    }
                    return;
                }
                if let Some(buf) = self.buffers.iter_mut().find(|b| b.id == buffer_id) {
                    let path = parts.get(1).map(PathBuf::from).or_else(|| buf.path.clone());
                    if let Some(ref p) = path {
                        if let Err(e) = std::fs::write(p, buf.to_string()) {
                            self.notify_error(format!("write failed: {e}"));
                        } else {
                            buf.mark_clean();
                            if buf.path.is_none() {
                                buf.path = Some(p.clone());
                                buf.name = p
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| "[No Name]".to_string());
                            }
                            self.lsp_did_save_buffer(buffer_id);
                            self.notify_info(format!("saved {}", p.display()));
                        }
                    }
                }
            }
            "q" | "quit" => {
                self.lsp_shutdown_all();
                self.quit_requested = true;
            }
            "wq" => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let buffer_id = win.buffer_id;
                if let Some(tree) = self.oil_trees.get_mut(&buffer_id) {
                    if let Some(buf) = self.buffers.iter_mut().find(|b| b.id == buffer_id) {
                        tree.oil_buffer = buf.to_string().lines().map(|s| s.to_string()).collect();
                        tree.apply_oil_changes();
                        buf.dirty = false;
                    }
                } else if let Some(buf) = self.buffers.iter_mut().find(|b| b.id == buffer_id)
                    && let Some(ref p) = buf.path.clone()
                {
                    if let Err(e) = std::fs::write(p, buf.to_string()) {
                        self.notify_error(format!("write failed: {e}"));
                    } else {
                        buf.mark_clean();
                        self.lsp_did_save_buffer(buffer_id);
                        self.notify_info(format!("saved {}", p.display()));
                    }
                }
                self.quit_requested = true;
            }
            "Oil" => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let buffer_id = win.buffer_id;
                let dir = self
                    .buffers
                    .iter()
                    .find(|b| b.id == buffer_id)
                    .and_then(|b| {
                        b.path
                            .as_ref()
                            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
                    })
                    .unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
                self.open_oil_buffer(ui, &dir);
            }
            "split" | "sp" => {
                ui.current_tab_mut()
                    .split(yvim_ui::SplitDirection::Vertical, 0.5);
            }
            "vsplit" | "vsp" => {
                ui.current_tab_mut()
                    .split(yvim_ui::SplitDirection::Horizontal, 0.5);
            }
            "terminal" | "term" => {
                self.open_terminal(ui, vim);
            }
            "popup" => {
                let body = parts.get(1..).map(|s| s.join(" ")).unwrap_or_default();
                self.show_popup_message("Message", &body);
            }
            "picker" => match parts.get(1).copied() {
                Some("buffers") => self.show_picker_buffers(),
                _ => self.show_picker_files(),
            },
            "menu" => {
                self.show_menu();
            }
            "dashboard" => {
                self.show_dashboard(ui);
            }
            "notify" => {
                let body = parts.get(1..).map(|s| s.join(" ")).unwrap_or_default();
                if !body.is_empty() {
                    self.notify_info(body);
                }
            }
            "e" | "edit" => {
                if let Some(path_str) = parts.get(1) {
                    let path = std::path::PathBuf::from(path_str);
                    let id = self.next_buffer_id;
                    self.next_buffer_id += 1;
                    let buf = yvim_buffer::Buffer::from_file(id, &path).unwrap_or_else(|_| {
                        let mut b = yvim_buffer::Buffer::new(id);
                        b.set_path(&path);
                        b.name = path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "[No Name]".to_string());
                        b
                    });
                    self.buffers.push(buf);
                    let tab = ui.current_tab_mut();
                    let win = tab.current_window_mut();
                    win.buffer_id = id;
                    win.view.cursor.line = 0;
                    win.view.cursor.col = 0;
                    win.ensure_cursor_visible();
                    self.refresh_syntax(id);
                    self.lsp_did_open(id);
                }
            }
            "bd" | "bdelete" => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let buffer_id = win.buffer_id;
                let terminal_id = win.terminal_id;
                self.lsp_did_close_buffer(buffer_id);
                self.buffers.retain(|b| b.id != buffer_id);
                self.syntax_spans.remove(&buffer_id);
                self.diagnostics.remove(&buffer_id);
                if let Some(id) = terminal_id {
                    let _ = self.terminal_manager.close(id);
                }
                let first_id = if let Some(first) = self.buffers.first() {
                    first.id
                } else {
                    let id = self.next_buffer_id;
                    self.next_buffer_id += 1;
                    self.buffers.push(yvim_buffer::Buffer::new(id));
                    id
                };
                let tab = ui.current_tab_mut();
                let win = tab.current_window_mut();
                win.buffer_id = first_id;
                win.terminal_id = None;
                win.view.cursor.line = 0;
                win.view.cursor.col = 0;
                win.ensure_cursor_visible();
            }
            "bn" | "bnext" => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let current_id = win.buffer_id;
                let current_idx = self
                    .buffers
                    .iter()
                    .position(|b| b.id == current_id)
                    .unwrap_or(0);
                let next_idx = (current_idx + 1) % self.buffers.len().max(1);
                if let Some(next) = self.buffers.get(next_idx) {
                    let tab = ui.current_tab_mut();
                    let win = tab.current_window_mut();
                    win.buffer_id = next.id;
                    win.ensure_cursor_visible();
                }
            }
            "bp" | "bprev" => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let current_id = win.buffer_id;
                let current_idx = self
                    .buffers
                    .iter()
                    .position(|b| b.id == current_id)
                    .unwrap_or(0);
                let prev_idx = if current_idx == 0 {
                    self.buffers.len().saturating_sub(1)
                } else {
                    current_idx - 1
                };
                if let Some(prev) = self.buffers.get(prev_idx) {
                    let tab = ui.current_tab_mut();
                    let win = tab.current_window_mut();
                    win.buffer_id = prev.id;
                    win.ensure_cursor_visible();
                }
            }
            "noh" | "nohlsearch" => {
                self.search_state.current_matches.clear();
            }
            "cd" => {
                if let Some(dir) = parts.get(1) {
                    let _ = std::env::set_current_dir(dir);
                }
            }
            "set" if parts.len() > 1 => {
                let opt = parts[1];
                let tab = ui.current_tab_mut();
                let win = tab.current_window_mut();
                match opt {
                    "number" => win.options.number = true,
                    "nonumber" => win.options.number = false,
                    "relativenumber" => win.options.relativenumber = true,
                    "norelativenumber" => win.options.relativenumber = false,
                    _ => {}
                }
            }
            "Format" => {
                self.lsp_format(ui);
            }
            "Rename" if parts.len() > 1 => {
                let new_name = parts[1..].join(" ");
                self.lsp_rename(ui, &new_name);
            }
            "LspDocumentSymbol" => {
                self.lsp_document_symbol(ui);
            }
            "LspCompletion" => {
                self.lsp_completion(ui);
            }
            "LspCodeActions" => {
                self.lsp_code_actions(ui);
            }
            "LspSignatureHelp" => {
                self.lsp_signature_help(ui);
            }
            "ls" | "buffers" | "files" => {
                let mut msg = String::from("Buffers:\n");
                for (i, buf) in self.buffers.iter().enumerate() {
                    let current = ui
                        .current_tab()
                        .windows
                        .get(&ui.current_tab().current_window)
                        .map(|w| w.buffer_id == buf.id)
                        .unwrap_or(false);
                    let marker = if current { "%" } else { " " };
                    let dirty = if buf.dirty { "+" } else { " " };
                    msg.push_str(&format!("{}{} {} \"{}\"\n", marker, dirty, i + 1, buf.name));
                }
                self.message = Some(msg);
            }
            "marks" => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let current_buffer = win.buffer_id;
                let mut msg = String::from("Marks:\n");
                for c in 'a'..='z' {
                    if let Some(mark) = self.marks.get(c, current_buffer) {
                        msg.push_str(&format!(
                            "{}  {} col {}\n",
                            c,
                            mark.pos.line + 1,
                            mark.pos.col + 1
                        ));
                    }
                }
                for c in 'A'..='Z' {
                    if let Some(mark) = self.marks.get(c, current_buffer) {
                        msg.push_str(&format!(
                            "{}  {} col {}\n",
                            c,
                            mark.pos.line + 1,
                            mark.pos.col + 1
                        ));
                    }
                }
                self.message = Some(msg);
            }
            "jumps" | "ju" => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let window_id = win.id.0;
                let mut msg = String::from("Jumps:\n");
                if let Some(jl) = self.jumplist.get(window_id) {
                    let current_idx = jl.current_index();
                    for (i, jump) in jl.jumps().iter().enumerate() {
                        let marker = if i + 1 == current_idx { ">" } else { " " };
                        msg.push_str(&format!(
                            "{}{} {} col {}\n",
                            marker,
                            i + 1,
                            jump.line + 1,
                            jump.col + 1
                        ));
                    }
                }
                self.message = Some(msg);
            }
            "registers" | "reg" => {
                let mut msg = String::from("Registers:\n");
                for c in 'a'..='z' {
                    if let Some(content) = self.registers.get_named(c)
                        && !content.is_empty()
                    {
                        let preview: String = content.to_text().chars().take(40).collect();
                        msg.push_str(&format!("\"{}   {}\n", c, preview));
                    }
                }
                let unnamed = self.registers.get_unnamed();
                if !unnamed.is_empty() {
                    let preview: String = unnamed.to_text().chars().take(40).collect();
                    msg.push_str(&format!("\"\"   {}\n", preview));
                }
                self.message = Some(msg);
            }
            "pwd" | "cw" => {
                let dir = std::env::current_dir()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|_| "?".to_string());
                self.message = Some(dir);
            }
            "undolist" | "undol" => {
                let tab = ui.current_tab();
                let win = tab.current_window();
                let buffer_id = win.buffer_id;
                let mut msg = String::from("Undo list:\n");
                if let Some(tree) = self.undo_trees.get(&buffer_id) {
                    msg.push_str(&format!("  Current node: {:?}\n", tree.current()));
                    msg.push_str(&format!("  Current seq: {}\n", tree.current_seq()));
                }
                self.message = Some(msg);
            }
            "help" | "h" => match yvim_docs::command::HelpCommand::parse(&cmd) {
                Ok(help) => match help.execute(&self.help_registry, 80) {
                    Ok(lines) => {
                        let topic = help.topic().to_string();
                        self.show_popup_message(&format!("Help: {topic}"), &lines.join("\n"));
                    }
                    Err(e) => self.notify_warn(format!("help: {e}")),
                },
                Err(e) => self.notify_warn(format!("help: {e}")),
            },
            name => self.notify_warn(format!("Unknown command: {name}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::editor::harness::TestHarness;
    use std::io::Write;

    #[test]
    fn empty_command_is_noop() {
        let mut h = TestHarness::new("hello");
        h.feed(":<CR>");
        assert_eq!(h.text(), "hello");
        assert_eq!(h.mode(), yvim_vim_engine::Mode::Normal);
    }

    #[test]
    fn unknown_command_is_noop() {
        let mut h = TestHarness::new("hello");
        h.feed(":doesnotexist<CR>");
        assert_eq!(h.text(), "hello");
    }

    #[test]
    fn set_number_toggles_options() {
        let mut h = TestHarness::new("hello");
        h.feed(":set number<CR>");
        assert!(h.ui.current_tab().current_window().options.number);
        h.feed(":set nonumber<CR>");
        assert!(!h.ui.current_tab().current_window().options.number);
        h.feed(":set relativenumber<CR>");
        assert!(h.ui.current_tab().current_window().options.relativenumber);
        h.feed(":set norelativenumber<CR>");
        assert!(!h.ui.current_tab().current_window().options.relativenumber);
    }

    #[test]
    fn bnext_cycles_and_bprev_reverses() {
        let mut h = TestHarness::new("first");
        h.editor
            .buffers
            .push(yvim_buffer::Buffer::new(h.editor.next_buffer_id));
        h.editor.next_buffer_id += 1;
        h.editor
            .buffers
            .push(yvim_buffer::Buffer::new(h.editor.next_buffer_id));
        h.editor.next_buffer_id += 1;

        let ids: Vec<u64> = h.editor.buffers.iter().map(|b| b.id).collect();
        assert_eq!(ids.len(), 3);

        h.feed(":bn<CR>");
        assert_eq!(h.ui.current_tab().current_window().buffer_id, ids[1]);
        h.feed(":bn<CR>");
        assert_eq!(h.ui.current_tab().current_window().buffer_id, ids[2]);
        h.feed(":bn<CR>");
        assert_eq!(h.ui.current_tab().current_window().buffer_id, ids[0]);

        h.feed(":bp<CR>");
        assert_eq!(h.ui.current_tab().current_window().buffer_id, ids[2]);
    }

    #[test]
    fn split_and_vsplit_create_windows() {
        let mut h = TestHarness::new("hello");
        let before = h.ui.current_tab().windows.len();
        h.feed(":split<CR>");
        assert_eq!(h.ui.current_tab().windows.len(), before + 1);
        h.feed(":vsplit<CR>");
        assert_eq!(h.ui.current_tab().windows.len(), before + 2);
    }

    #[test]
    fn write_saves_buffer_to_disk() {
        let tmp = tempfile::NamedTempFile::new().unwrap();
        let path = tmp.path().to_path_buf();
        {
            let mut h = TestHarness::new("persist me");
            let buf = h.editor.buffers.first_mut().unwrap();
            buf.set_path(&path);
            buf.name = path.file_name().unwrap().to_string_lossy().to_string();
            h.feed(":write<CR>");
        }
        let content = std::fs::read_to_string(&path).unwrap();
        assert_eq!(content, "persist me");
    }

    #[test]
    fn write_with_argument_saves_to_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output.txt");
        let mut h = TestHarness::new("arg save");
        h.feed(&format!(":write {}<CR>", path.display()));
        let content = std::fs::read_to_string(&path).unwrap();
        assert_eq!(content, "arg save");
    }

    #[test]
    fn quit_requests_exit() {
        let mut h = TestHarness::new("hello");
        h.feed(":quit<CR>");
        assert!(h.editor.quit_requested);
    }

    #[test]
    fn nohlsearch_clears_matches() {
        let mut h = TestHarness::new("hello world");
        h.feed("/hello<CR>");
        assert!(!h.editor.search_state.current_matches.is_empty());
        h.feed(":noh<CR>");
        assert!(h.editor.search_state.current_matches.is_empty());
    }

    #[test]
    fn ls_command_lists_buffers() {
        let mut h = TestHarness::new("alpha");
        h.editor.buffers[0].name = "alpha".to_string();
        let mut second = yvim_buffer::Buffer::new(h.editor.next_buffer_id);
        second.name = "beta".to_string();
        h.editor.next_buffer_id += 1;
        h.editor.buffers.push(second);
        h.feed(":ls<CR>");
        let msg = h.editor.message.as_ref().unwrap();
        assert!(msg.contains("Buffers:"));
        assert!(msg.contains("alpha"));
        assert!(msg.contains("beta"));
    }

    #[test]
    fn pwd_command_sets_message() {
        let mut h = TestHarness::new("hello");
        h.feed(":pwd<CR>");
        let msg = h.editor.message.as_ref().unwrap();
        assert!(!msg.is_empty());
    }

    #[test]
    fn registers_command_lists_registers() {
        let mut h = TestHarness::new("hello world");
        h.feed("\"ayiw");
        h.feed(":registers<CR>");
        let msg = h.editor.message.as_ref().unwrap();
        assert!(msg.contains("Registers:"));
        assert!(msg.contains("\"a   hello"));
    }

    #[test]
    fn edit_opens_file() {
        let mut tmp = tempfile::NamedTempFile::new().unwrap();
        write!(tmp, "edited content").unwrap();
        let path = tmp.path().to_path_buf();
        let mut h = TestHarness::new("hello");
        h.feed(&format!(":edit {}<CR>", path.display()));
        assert_eq!(h.text(), "edited content");
    }

    #[test]
    fn marks_command_lists_marks() {
        let mut h = TestHarness::new("hello world");
        h.feed("ma:marks<CR>");
        let msg = h.editor.message.as_ref().unwrap();
        assert!(msg.contains("a  1 col 1"));
    }

    #[test]
    fn help_command_opens_popup() {
        let mut h = TestHarness::new("hello");
        h.feed(":help motion_w<CR>");
        assert!(h.editor.popup.is_some());
        let popup = h.editor.popup.as_ref().unwrap();
        assert!(popup.title.as_deref().unwrap().contains("motion_w"));
    }

    #[test]
    fn help_unknown_topic_posts_warning() {
        let mut h = TestHarness::new("hello");
        h.feed(":help xyzzy_not_found<CR>");
        assert!(h.editor.popup.is_none());
        assert!(h.editor.notifications.len() >= 1);
        let rendered = h.editor.notifications.render(80);
        assert!(rendered.iter().any(|line| line.contains("xyzzy_not_found")));
    }

    #[test]
    fn oil_command_opens_and_write_applies_rename() {
        let tmp = tempfile::tempdir().unwrap();
        let original_dir = std::env::current_dir().unwrap();
        std::env::set_current_dir(tmp.path()).unwrap();

        std::fs::File::create(tmp.path().join("old.txt")).unwrap();

        let mut h = TestHarness::new("hello");
        h.feed(":Oil<CR>");

        let buffer_id = h.ui.current_tab().current_window().buffer_id;
        assert!(h.editor.oil_trees.contains_key(&buffer_id));
        let buf = h
            .editor
            .buffers
            .iter_mut()
            .find(|b| b.id == buffer_id)
            .unwrap();
        assert!(buf.name.starts_with("oil://"));

        buf.set_text("📄 renamed.txt");
        buf.dirty = true;

        h.feed(":w<CR>");

        assert!(tmp.path().join("renamed.txt").exists());
        assert!(!tmp.path().join("old.txt").exists());

        std::env::set_current_dir(original_dir).unwrap();
    }
}
