use crate::commands::*;
use std::path::PathBuf;

pub struct ExParser;

impl ExParser {
    pub fn parse(input: &str) -> ExCommand {
        let input = input.trim();
        if input.is_empty() {
            return ExCommand::NoOp;
        }

        let (range, rest) = parse_range(input);
        let rest = rest.trim_start();

        if rest.is_empty() {
            // A range with no command (e.g. `:5`) is not a known command.
            return if range.is_some() {
                ExCommand::Unknown(input.to_string())
            } else {
                ExCommand::NoOp
            };
        }

        let default_range = RangeSpec::Range(RangeBound::Current, RangeBound::Current);

        // Substitute commands have their own delimiter-aware parser and must
        // not be split on internal spaces (e.g. `:s/foo bar/baz/`).
        if is_substitute_command(rest) {
            return match yvim_vim_search::SubstituteState::parse(rest) {
                Some(state) => ExCommand::Substitute {
                    range: range.unwrap_or(default_range),
                    pattern: state.pattern,
                    replacement: state.replacement,
                    flags: state.flags,
                },
                None => ExCommand::Unknown(input.to_string()),
            };
        }

        let (cmd, rest) = split_command(rest);
        let rest = rest.trim();
        let has_bang = rest.starts_with('!');
        let rest = if has_bang {
            rest[1..].trim_start()
        } else {
            rest
        };

        match cmd {
            "w" | "wr" | "wri" | "writ" | "write" => ExCommand::Write {
                path: parse_path(rest),
            },
            "wq" => ExCommand::WriteQuit { force: has_bang },
            "x" | "xit" | "exi" | "exit" => ExCommand::WriteQuit { force: has_bang },
            "q" | "qu" | "qui" | "quit" => ExCommand::Quit { force: has_bang },
            "e" | "ed" | "edi" | "edit" => ExCommand::Edit {
                path: parse_path(rest),
            },
            "sp" | "spl" | "spli" | "split" => ExCommand::Split {
                path: parse_path(rest),
            },
            "vs" | "vsp" | "vspl" | "vspli" | "vsplit" => ExCommand::VSplit {
                path: parse_path(rest),
            },
            "bd" | "bde" | "bdel" | "bdele" | "bdelet" | "bdelete" => ExCommand::BufferDelete {
                id: parse_u64(rest),
                force: has_bang,
            },
            "bn" | "bne" | "bnex" | "bnext" => ExCommand::BufferNext,
            "bp" | "bpr" | "bpre" | "bprev" | "bprevi" | "bprevio" | "bpreviou" | "bprevious" => {
                ExCommand::BufferPrevious
            }
            "set" => parse_set(rest),
            "nu" | "num" | "numb" | "numbe" | "number" => ExCommand::SetNumber(true),
            "nonu" | "nonum" | "nonumb" | "nonumbe" | "nonumber" => ExCommand::SetNumber(false),
            "rnu" | "relat" | "relati" | "relativ" | "relative" | "relativenumber" => {
                ExCommand::SetRelativeNumber(true)
            }
            "nornu" | "norelativenumber" => ExCommand::SetRelativeNumber(false),
            "ls" | "buffers" | "files" => ExCommand::Buffers,
            "marks" => ExCommand::Marks,
            "jumps" | "ju" => ExCommand::Jumps,
            "registers" | "reg" => ExCommand::Registers,
            "pwd" | "cw" => ExCommand::Pwd,
            "undolist" | "undol" => ExCommand::Undolist,
            "cd" | "chd" | "chdir" => ExCommand::Cd {
                path: parse_path(rest),
            },
            "noh" | "nohl" | "nohls" | "nohlsearch" => ExCommand::NoHighlight,
            "d" | "de" | "del" | "dele" | "delet" | "delete" => ExCommand::Delete {
                range: range.unwrap_or(default_range),
            },
            _ => ExCommand::Unknown(input.to_string()),
        }
    }
}

fn is_substitute_command(s: &str) -> bool {
    let s = s.trim_start();
    if let Some(rest) = s.strip_prefix("substitute") {
        let rest = rest.trim_start();
        return !rest.is_empty() && rest.starts_with(|c: char| !c.is_alphanumeric());
    }
    if let Some(rest) = s.strip_prefix('s') {
        let rest = rest.trim_start();
        return !rest.is_empty() && rest.starts_with(|c: char| !c.is_alphanumeric());
    }
    false
}

fn parse_range(s: &str) -> (Option<RangeSpec>, &str) {
    let s = s.trim_start();
    if s.is_empty() {
        return (None, s);
    }
    let first = s.chars().next().unwrap();
    if first == '%' {
        let rest = &s[1..];
        if rest.is_empty() || rest.starts_with(' ') || rest.starts_with(|c: char| c.is_alphabetic())
        {
            return (Some(RangeSpec::Whole), rest);
        }
        return (None, s);
    }
    if matches!(first, '.' | '$' | '0'..='9')
        && let (Some(bound), rest) = parse_bound(s)
    {
        let rest = rest.trim_start();
        if let Some(rest) = rest.strip_prefix(',') {
            if let (Some(bound2), rest) = parse_bound(rest.trim_start()) {
                return (Some(RangeSpec::Range(bound, bound2)), rest);
            }
            // Invalid second bound; back out entirely.
            return (None, s);
        }
        // A single bound is treated as a one-line range.
        return (Some(RangeSpec::Range(bound, bound)), rest);
    }
    (None, s)
}

fn parse_bound(s: &str) -> (Option<RangeBound>, &str) {
    let s = s.trim_start();
    if s.is_empty() {
        return (None, s);
    }
    if let Some(rest) = s.strip_prefix('.') {
        (Some(RangeBound::Current), rest)
    } else if let Some(rest) = s.strip_prefix('$') {
        (Some(RangeBound::Last), rest)
    } else if let Some((n, rest)) = parse_digits(s) {
        // Vim line numbers are 1-based; 0 is not a valid address.
        if n == 0 {
            (None, s)
        } else {
            (Some(RangeBound::Absolute(n)), rest)
        }
    } else {
        (None, s)
    }
}

fn parse_digits(s: &str) -> Option<(u64, &str)> {
    let mut end = 0;
    for (i, c) in s.char_indices() {
        if c.is_ascii_digit() {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    let n = s[..end].parse().ok()?;
    Some((n, &s[end..]))
}

fn split_command(input: &str) -> (&str, &str) {
    // Command ends at first space or at bang
    if let Some(bang) = input.find('!') {
        if let Some(space) = input.find(' ')
            && space < bang
        {
            return input.split_at(space);
        }
        return (&input[..bang], &input[bang..]);
    }
    match input.find(' ') {
        Some(i) => input.split_at(i),
        None => (input, ""),
    }
}

fn parse_path(s: &str) -> Option<PathBuf> {
    let s = s.trim();
    if s.is_empty() {
        None
    } else {
        Some(PathBuf::from(s))
    }
}

fn parse_u64(s: &str) -> Option<u64> {
    s.trim().parse().ok()
}

fn parse_set(rest: &str) -> ExCommand {
    let rest = rest.trim();
    if rest.is_empty() {
        return ExCommand::NoOp;
    }
    // Handle "nooption" form
    if let Some(opt) = rest.strip_prefix("no") {
        return match opt {
            "nu" | "number" => ExCommand::SetNumber(false),
            "rnu" | "relativenumber" => ExCommand::SetRelativeNumber(false),
            _ => ExCommand::Set {
                option: opt.to_string(),
                value: Some("false".to_string()),
            },
        };
    }
    // Handle "option?" form (query)
    if rest.ends_with('?') {
        return ExCommand::NoOp;
    }
    // Handle "option=value" or "option:value"
    if let Some(eq) = rest.find('=').or_else(|| rest.find(':')) {
        let opt = rest[..eq].trim().to_string();
        let val = rest[eq + 1..].trim().to_string();
        return match opt.as_str() {
            "nu" | "number" => ExCommand::SetNumber(parse_bool(&val)),
            "rnu" | "relativenumber" => ExCommand::SetRelativeNumber(parse_bool(&val)),
            _ => ExCommand::Set {
                option: opt,
                value: Some(val),
            },
        };
    }
    // Toggle form: "option" or "invoption"
    match rest {
        "nu" | "number" => ExCommand::SetNumber(true),
        "rnu" | "relativenumber" => ExCommand::SetRelativeNumber(true),
        "nonu" | "nonumber" => ExCommand::SetNumber(false),
        "nornu" | "norelativenumber" => ExCommand::SetRelativeNumber(false),
        _ => ExCommand::Set {
            option: rest.to_string(),
            value: None,
        },
    }
}

fn parse_bool(s: &str) -> bool {
    matches!(s.trim(), "1" | "true" | "yes" | "on")
}
