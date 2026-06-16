//! Read-only and special registers (: . % # = / * +).

use crate::content::RegisterContent;
use crate::types::RegisterType;

pub struct SpecialRegisters {
    last_command: String,
    last_inserted: String,
    current_file: String,
    alternate_file: String,
    expression_buffer: String,
    search_pattern: String,
    clipboard_star: String,
    clipboard_plus: String,
}

impl Default for SpecialRegisters {
    fn default() -> Self {
        Self::new()
    }
}

impl SpecialRegisters {
    pub fn new() -> Self {
        Self {
            last_command: String::new(),
            last_inserted: String::new(),
            current_file: String::new(),
            alternate_file: String::new(),
            expression_buffer: String::new(),
            search_pattern: String::new(),
            clipboard_star: String::new(),
            clipboard_plus: String::new(),
        }
    }

    pub fn get(&self, name: char) -> Option<RegisterContent> {
        match name {
            ':' => Some(RegisterContent::from_str(
                &self.last_command,
                RegisterType::Charwise,
            )),
            '.' => Some(RegisterContent::from_str(
                &self.last_inserted,
                RegisterType::Charwise,
            )),
            '%' => Some(RegisterContent::from_str(
                &self.current_file,
                RegisterType::Charwise,
            )),
            '#' => Some(RegisterContent::from_str(
                &self.alternate_file,
                RegisterType::Charwise,
            )),
            '=' => Some(RegisterContent::from_str(
                &self.expression_buffer,
                RegisterType::Charwise,
            )),
            '/' => Some(RegisterContent::from_str(
                &self.search_pattern,
                RegisterType::Charwise,
            )),
            '*' => Some(RegisterContent::from_str(
                &self.clipboard_star,
                RegisterType::Charwise,
            )),
            '+' => Some(RegisterContent::from_str(
                &self.clipboard_plus,
                RegisterType::Charwise,
            )),
            _ => None,
        }
    }

    pub fn set(&mut self, name: char, content: &RegisterContent) -> bool {
        let text = content.to_text();
        match name {
            ':' => self.last_command = text,
            '.' => self.last_inserted = text,
            '%' => self.current_file = text,
            '#' => self.alternate_file = text,
            '=' => self.expression_buffer = text,
            '/' => self.search_pattern = text,
            '*' => self.clipboard_star = text,
            '+' => self.clipboard_plus = text,
            _ => return false,
        }
        true
    }

    pub fn search_pattern(&self) -> &str {
        &self.search_pattern
    }

    pub fn set_search_pattern(&mut self, pattern: String) {
        self.search_pattern = pattern;
    }

    #[allow(dead_code)]
    pub fn last_command(&self) -> &str {
        &self.last_command
    }

    pub fn set_last_command(&mut self, cmd: String) {
        self.last_command = cmd;
    }

    #[allow(dead_code)]
    pub fn last_inserted(&self) -> &str {
        &self.last_inserted
    }

    pub fn set_last_inserted(&mut self, text: String) {
        self.last_inserted = text;
    }

    #[allow(dead_code)]
    pub fn current_file(&self) -> &str {
        &self.current_file
    }

    pub fn set_current_file(&mut self, path: String) {
        self.current_file = path;
    }

    #[allow(dead_code)]
    pub fn alternate_file(&self) -> &str {
        &self.alternate_file
    }

    pub fn set_alternate_file(&mut self, path: String) {
        self.alternate_file = path;
    }

    pub fn expression(&self) -> &str {
        &self.expression_buffer
    }

    pub fn set_expression(&mut self, expr: String) {
        self.expression_buffer = expr;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_invalid_returns_none() {
        let regs = SpecialRegisters::new();
        assert!(regs.get('x').is_none());
        assert!(regs.get('a').is_none());
    }

    #[test]
    fn test_set_invalid_returns_false() {
        let mut regs = SpecialRegisters::new();
        let content = RegisterContent::from_str("ignored", RegisterType::Charwise);
        assert!(!regs.set('x', &content));
        assert!(!regs.set('a', &content));
    }

    #[test]
    fn test_set_get_roundtrip_all_specials() {
        let mut regs = SpecialRegisters::new();
        let pairs = [
            (':', "last command"),
            ('.', "last inserted"),
            ('%', "current file"),
            ('#', "alternate file"),
            ('=', "1 + 2"),
            ('/', "search pattern"),
            ('*', "clipboard star"),
            ('+', "clipboard plus"),
        ];
        for (name, text) in pairs {
            let content = RegisterContent::from_str(text, RegisterType::Charwise);
            assert!(regs.set(name, &content));
            assert_eq!(regs.get(name).unwrap().to_text(), text);
            assert_eq!(regs.get(name).unwrap().reg_type, RegisterType::Charwise);
        }
    }

    #[test]
    fn test_search_pattern_accessor() {
        let mut regs = SpecialRegisters::new();
        regs.set_search_pattern("foo.*bar".to_string());
        assert_eq!(regs.search_pattern(), "foo.*bar");
        assert_eq!(regs.get('/').unwrap().to_text(), "foo.*bar");
    }

    #[test]
    fn test_last_command_accessor() {
        let mut regs = SpecialRegisters::new();
        regs.set_last_command("echo hello".to_string());
        assert_eq!(regs.last_command(), "echo hello");
    }

    #[test]
    fn test_last_inserted_accessor() {
        let mut regs = SpecialRegisters::new();
        regs.set_last_inserted("inserted text".to_string());
        assert_eq!(regs.last_inserted(), "inserted text");
    }

    #[test]
    fn test_current_and_alternate_file_accessors() {
        let mut regs = SpecialRegisters::new();
        regs.set_current_file("/tmp/a.txt".to_string());
        regs.set_alternate_file("/tmp/b.txt".to_string());
        assert_eq!(regs.current_file(), "/tmp/a.txt");
        assert_eq!(regs.alternate_file(), "/tmp/b.txt");
    }

    #[test]
    fn test_empty_special_register_is_empty_content() {
        let regs = SpecialRegisters::new();
        assert!(regs.get(':').unwrap().is_empty());
    }
}
