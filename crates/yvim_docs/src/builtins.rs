//! Built-in help topics for YVIM commands, motions, and options.

use crate::HelpTopic;

/// Populate a registry with built-in help topics.
pub fn register_builtins(registry: &mut crate::HelpRegistry) {
    for topic in builtin_topics() {
        registry.register(topic);
    }
}

/// Return the list of built-in help topics.
pub fn builtin_topics() -> Vec<HelpTopic> {
    vec![
        // Motions
        motion_w(),
        motion_b(),
        motion_e(),
        motion_gg(),
        motion_gg_cap(),
        motion_hjkl(),
        // Operators
        operator_d(),
        operator_c(),
        operator_y(),
        operator_p(),
        // Commands
        command_write(),
        command_quit(),
        command_edit(),
        // Options
        option_number(),
        option_relativenumber(),
        option_wrap(),
        // Modes
        mode_normal(),
        mode_insert(),
        mode_visual(),
    ]
}

fn motion_w() -> HelpTopic {
    HelpTopic::new(
        "motion_w",
        "Word motion",
        r#"Move the cursor forward to the start of the next word.

In Normal and Visual mode `w` advances by one word.
A word is a sequence of letters, digits, and underscores,
or a sequence of other non-blank characters.

## Examples
- `3w` — move forward 3 words
- `w`  — move forward 1 word

## See also
- `e` — forward to the end of a word
- `b` — backward to the start of a word"#,
    )
    .with_tag("motion")
    .with_tag("normal-mode")
    .with_tag("visual-mode")
    .with_see_also("motion_e")
    .with_see_also("motion_b")
}

fn motion_b() -> HelpTopic {
    HelpTopic::new(
        "motion_b",
        "Backward word motion",
        "Move the cursor backward to the start of the previous word.",
    )
    .with_tag("motion")
    .with_tag("normal-mode")
    .with_tag("visual-mode")
    .with_see_also("motion_w")
}

fn motion_e() -> HelpTopic {
    HelpTopic::new(
        "motion_e",
        "End of word motion",
        "Move the cursor forward to the end of the next word.",
    )
    .with_tag("motion")
    .with_tag("normal-mode")
    .with_tag("visual-mode")
    .with_see_also("motion_w")
}

fn motion_gg() -> HelpTopic {
    HelpTopic::new(
        "motion_gg",
        "Go to first line",
        "Move the cursor to the first line of the buffer.",
    )
    .with_tag("motion")
    .with_tag("normal-mode")
    .with_see_also("motion_G")
}

fn motion_gg_cap() -> HelpTopic {
    HelpTopic::new(
        "motion_G",
        "Go to last line",
        "Move the cursor to the last line of the buffer.",
    )
    .with_tag("motion")
    .with_tag("normal-mode")
    .with_see_also("motion_gg")
}

fn motion_hjkl() -> HelpTopic {
    HelpTopic::new(
        "motion_hjkl",
        "Cursor movement",
        r#"Move the cursor one character in the given direction.

| Key | Direction |
|-----|-----------|
| `h` | left      |
| `j` | down      |
| `k` | up        |
| `l` | right     |

These are the primary navigation keys in Normal mode."#,
    )
    .with_tag("motion")
    .with_tag("normal-mode")
    .with_tag("visual-mode")
}

fn operator_d() -> HelpTopic {
    HelpTopic::new(
        "operator_d",
        "Delete operator",
        r#"Delete text covered by a motion or text object.

## Usage
`d{motion}` — delete text described by `{motion}`

## Examples
- `dd` — delete the current line
- `dw` — delete to the start of the next word
- `d$` — delete to the end of the line
- `daw` — delete around a word

The deleted text is placed in a register (default `"`)."#,
    )
    .with_tag("operator")
    .with_tag("normal-mode")
    .with_tag("deletion")
    .with_see_also("operator_c")
    .with_see_also("operator_y")
}

fn operator_c() -> HelpTopic {
    HelpTopic::new(
        "operator_c",
        "Change operator",
        "Delete text and enter Insert mode. Equivalent to `d` followed by `i`.",
    )
    .with_tag("operator")
    .with_tag("normal-mode")
    .with_tag("insertion")
    .with_see_also("operator_d")
}

fn operator_y() -> HelpTopic {
    HelpTopic::new(
        "operator_y",
        "Yank operator",
        "Copy (yank) text covered by a motion into a register without deleting it.",
    )
    .with_tag("operator")
    .with_tag("normal-mode")
    .with_tag("yank")
    .with_see_also("operator_p")
}

fn operator_p() -> HelpTopic {
    HelpTopic::new(
        "operator_p",
        "Put operator",
        "Paste the contents of a register after the cursor.",
    )
    .with_tag("operator")
    .with_tag("normal-mode")
    .with_tag("paste")
    .with_see_also("operator_y")
}

fn command_write() -> HelpTopic {
    HelpTopic::new(
        "command_write",
        ":write — Save file",
        r#"Write the current buffer to its associated file.

## Usage
```
:w[rite]
:w[rite] {path}
```

If `{path}` is given, write to that path instead.
"#,
    )
    .with_tag("command")
    .with_tag("ex")
    .with_tag("file-io")
}

fn command_quit() -> HelpTopic {
    HelpTopic::new(
        "command_quit",
        ":quit — Close window",
        "Close the current window. If it is the last window, exit YVIM.",
    )
    .with_tag("command")
    .with_tag("ex")
    .with_tag("window")
}

fn command_edit() -> HelpTopic {
    HelpTopic::new(
        "command_edit",
        ":edit — Open file",
        "Open a file for editing in the current window.",
    )
    .with_tag("command")
    .with_tag("ex")
    .with_tag("file-io")
}

fn option_number() -> HelpTopic {
    HelpTopic::new(
        "option_number",
        "number — Show line numbers",
        "Display absolute line numbers in the gutter.",
    )
    .with_tag("option")
    .with_tag("display")
}

fn option_relativenumber() -> HelpTopic {
    HelpTopic::new(
        "option_relativenumber",
        "relativenumber — Show relative line numbers",
        "Display line numbers relative to the cursor position.",
    )
    .with_tag("option")
    .with_tag("display")
    .with_see_also("option_number")
}

fn option_wrap() -> HelpTopic {
    HelpTopic::new(
        "option_wrap",
        "wrap — Line wrapping",
        "Wrap long lines at the edge of the window instead of scrolling horizontally.",
    )
    .with_tag("option")
    .with_tag("display")
}

fn mode_normal() -> HelpTopic {
    HelpTopic::new(
        "mode_normal",
        "Normal mode",
        "The default mode for navigation and executing operators. Press `<Esc>` to return to Normal mode from any other mode.",
    )
    .with_tag("mode")
    .with_tag("basics")
}

fn mode_insert() -> HelpTopic {
    HelpTopic::new(
        "mode_insert",
        "Insert mode",
        "Mode for inserting text. Enter with `i`, `a`, `o`, etc.",
    )
    .with_tag("mode")
    .with_tag("basics")
}

fn mode_visual() -> HelpTopic {
    HelpTopic::new(
        "mode_visual",
        "Visual mode",
        "Mode for selecting text. Enter with `v` (char), `V` (line), or `<C-v>` (block).",
    )
    .with_tag("mode")
    .with_tag("basics")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_topics() {
        let topics = builtin_topics();
        assert!(!topics.is_empty());
        assert!(topics.iter().any(|t| t.name == "motion_w"));
        assert!(topics.iter().any(|t| t.name == "command_write"));
    }

    #[test]
    fn test_register_builtins() {
        let mut reg = crate::HelpRegistry::new();
        register_builtins(&mut reg);
        assert!(!reg.is_empty());
        assert!(reg.get("motion_w").is_some());
        assert!(reg.get("mode_insert").is_some());
    }
}
