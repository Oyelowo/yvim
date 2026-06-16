//! Full register manager.

use crate::content::RegisterContent;
use crate::expression::evaluate_expression;
use crate::named::NamedRegisters;
use crate::numbered::NumberedRegisters;
use crate::special::SpecialRegisters;
use crate::types::RegisterType;
use yvim_clipboard::Clipboard;

/// Full register manager.
pub struct RegisterManager {
    unnamed: RegisterContent,
    small_delete: RegisterContent,
    numbered: NumberedRegisters,
    named: NamedRegisters,
    special: SpecialRegisters,
    clipboard: Option<Clipboard>,
}

impl Default for RegisterManager {
    fn default() -> Self {
        Self::new()
    }
}

impl RegisterManager {
    pub fn new() -> Self {
        Self {
            unnamed: RegisterContent::empty(),
            small_delete: RegisterContent::empty(),
            numbered: NumberedRegisters::new(),
            named: NamedRegisters::new(),
            special: SpecialRegisters::new(),
            clipboard: None,
        }
    }

    /// Attach a system clipboard handle.
    ///
    /// When attached, the `*` and `+` registers read from and write to the
    /// OS clipboard. Reading or writing fails silently and falls back to the
    /// in-memory special-register cache if the clipboard is unavailable.
    pub fn with_clipboard(mut self, clipboard: Clipboard) -> Self {
        self.clipboard = Some(clipboard);
        self
    }

    pub fn get(&self, name: char) -> Option<RegisterContent> {
        match name {
            '"' => Some(self.unnamed.clone()),
            '0'..='9' => self.numbered.get((name as u8 - b'0') as usize).cloned(),
            'a'..='z' | 'A'..='Z' => self.named.get_owned(name),
            '-' => Some(self.small_delete.clone()),
            ':' | '.' | '%' | '#' | '=' | '/' => self.special.get(name),
            '*' | '+' => self.get_clipboard_register(name),
            '_' => Some(RegisterContent::empty()),
            _ => None,
        }
    }

    pub fn set(&mut self, name: char, content: RegisterContent) -> bool {
        match name {
            '"' => {
                self.unnamed = content;
                true
            }
            '0'..='9' => {
                self.numbered.set((name as u8 - b'0') as usize, content);
                true
            }
            'a'..='z' | 'A'..='Z' => {
                self.named.set(name, content);
                true
            }
            '-' => {
                self.small_delete = content;
                true
            }
            ':' | '.' | '%' | '#' | '=' | '/' => self.special.set(name, &content),
            '*' | '+' => self.set_clipboard_register(name, content),
            '_' => true,
            _ => false,
        }
    }

    pub fn push_numbered(&mut self, content: RegisterContent, is_yank: bool) {
        self.numbered.push(content, is_yank);
    }

    pub fn set_unnamed(&mut self, content: RegisterContent, push_history: bool, is_yank: bool) {
        self.unnamed = content.clone();
        if push_history {
            self.push_numbered(content, is_yank);
        }
    }

    pub fn get_unnamed(&self) -> &RegisterContent {
        &self.unnamed
    }

    pub fn get_small_delete(&self) -> &RegisterContent {
        &self.small_delete
    }

    pub fn get_numbered(&self, idx: usize) -> Option<&RegisterContent> {
        self.numbered.get(idx)
    }

    pub fn get_named(&self, name: char) -> Option<&RegisterContent> {
        self.named.get(name)
    }

    pub fn set_search_pattern(&mut self, pattern: String) {
        self.special.set_search_pattern(pattern);
    }

    pub fn get_search_pattern(&self) -> &str {
        self.special.search_pattern()
    }

    #[allow(dead_code)] // reserved for :@ repeat / last command register integration
    pub fn set_last_command(&mut self, cmd: String) {
        self.special.set_last_command(cmd);
    }

    #[allow(dead_code)] // reserved for insert-mode register integration
    pub fn set_last_inserted(&mut self, text: String) {
        self.special.set_last_inserted(text);
    }

    #[allow(dead_code)] // reserved for %# alternate-file register integration
    pub fn set_current_file(&mut self, path: String) {
        self.special.set_current_file(path);
    }

    #[allow(dead_code)] // reserved for %# alternate-file register integration
    pub fn set_alternate_file(&mut self, path: String) {
        self.special.set_alternate_file(path);
    }

    pub fn set_expression(&mut self, expr: String) {
        self.special.set_expression(expr);
    }

    pub fn get_expression(&self) -> &str {
        self.special.expression()
    }

    pub fn evaluate_expression(&self) -> String {
        evaluate_expression(self.get_expression())
    }

    pub fn clear(&mut self) {
        let clipboard = self.clipboard.clone();
        *self = Self::new();
        self.clipboard = clipboard;
    }

    pub fn list_named(&self) -> Vec<(char, &RegisterContent)> {
        self.named.list()
    }

    /// Read a clipboard register (`*` or `+`).
    fn get_clipboard_register(&self, name: char) -> Option<RegisterContent> {
        if let Some(cb) = &self.clipboard
            && let Some(text) = cb.get_text()
        {
            // Keep a cached copy so that falling back works if the clipboard
            // becomes unavailable later.
            let content = RegisterContent::from_str(&text, RegisterType::Charwise);
            return Some(content);
        }
        self.special.get(name)
    }

    /// Write a clipboard register (`*` or `+`).
    fn set_clipboard_register(&mut self, name: char, content: RegisterContent) -> bool {
        let text = content.to_text();
        if let Some(cb) = &self.clipboard
            && cb.set_text(&text).is_ok()
        {
            // Cache the value so reads are consistent even if the OS
            // clipboard changes or becomes temporarily unavailable.
            return self.special.set(name, &content);
        }
        self.special.set(name, &content)
    }
}

#[cfg(test)]
mod tests;
