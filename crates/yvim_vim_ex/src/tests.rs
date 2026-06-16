// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

use super::*;
use std::path::PathBuf;
use std::sync::Mutex;

/// Global lock for tests that mutate `std::env::current_dir`, which is process-wide.
static CURRENT_DIR_LOCK: Mutex<()> = Mutex::new(());

#[test]
fn test_parse_write() {
    assert!(matches!(
        ExParser::parse("w"),
        ExCommand::Write { path: None }
    ));
    assert!(
        matches!(ExParser::parse("write /tmp/test.txt"), ExCommand::Write { path: Some(p) } if p == PathBuf::from("/tmp/test.txt"))
    );
}

#[test]
fn test_parse_quit() {
    assert!(matches!(
        ExParser::parse("q"),
        ExCommand::Quit { force: false }
    ));
    assert!(matches!(
        ExParser::parse("q!"),
        ExCommand::Quit { force: true }
    ));
    assert!(matches!(
        ExParser::parse("quit!"),
        ExCommand::Quit { force: true }
    ));
}

#[test]
fn test_parse_wq() {
    assert!(matches!(
        ExParser::parse("wq"),
        ExCommand::WriteQuit { force: false }
    ));
}

#[test]
fn test_parse_edit() {
    assert!(matches!(
        ExParser::parse("e"),
        ExCommand::Edit { path: None }
    ));
    assert!(
        matches!(ExParser::parse("edit foo.rs"), ExCommand::Edit { path: Some(p) } if p == PathBuf::from("foo.rs"))
    );
}

#[test]
fn test_parse_split() {
    assert!(matches!(
        ExParser::parse("sp"),
        ExCommand::Split { path: None }
    ));
    assert!(matches!(
        ExParser::parse("vs"),
        ExCommand::VSplit { path: None }
    ));
}

#[test]
fn test_parse_buffer() {
    assert!(matches!(ExParser::parse("bn"), ExCommand::BufferNext));
    assert!(matches!(ExParser::parse("bp"), ExCommand::BufferPrevious));
    assert!(matches!(
        ExParser::parse("bd 2"),
        ExCommand::BufferDelete {
            id: Some(2),
            force: false
        }
    ));
}

#[test]
fn test_parse_set_number() {
    assert!(matches!(
        ExParser::parse("set nu"),
        ExCommand::SetNumber(true)
    ));
    assert!(matches!(
        ExParser::parse("set nonu"),
        ExCommand::SetNumber(false)
    ));
    assert!(matches!(
        ExParser::parse("number"),
        ExCommand::SetNumber(true)
    ));
    assert!(matches!(
        ExParser::parse("nonumber"),
        ExCommand::SetNumber(false)
    ));
}

// --- Edge-case parser tests ---

#[test]
fn test_parse_empty() {
    assert!(matches!(ExParser::parse(""), ExCommand::NoOp));
    assert!(matches!(ExParser::parse("   "), ExCommand::NoOp));
}

#[test]
fn test_parse_unknown() {
    let cmd = ExParser::parse("notacommand");
    assert!(matches!(cmd, ExCommand::Unknown(s) if s == "notacommand"));
}

#[test]
fn test_parse_set_value() {
    assert!(matches!(
        ExParser::parse("set nu=1"),
        ExCommand::SetNumber(true)
    ));
    assert!(matches!(
        ExParser::parse("set nu=0"),
        ExCommand::SetNumber(false)
    ));
    assert!(matches!(
        ExParser::parse("set relativenumber=true"),
        ExCommand::SetRelativeNumber(true)
    ));
}

#[test]
fn test_parse_no_option() {
    let cmd = ExParser::parse("set noswapfile");
    assert!(
        matches!(cmd, ExCommand::Set { option, value: Some(v) } if option == "swapfile" && v == "false")
    );
}

#[test]
fn test_parse_buffer_bang() {
    assert!(matches!(
        ExParser::parse("bd! 3"),
        ExCommand::BufferDelete {
            id: Some(3),
            force: true
        }
    ));
}

#[test]
fn test_parse_relative_number() {
    assert!(matches!(
        ExParser::parse("set rnu"),
        ExCommand::SetRelativeNumber(true)
    ));
    assert!(matches!(
        ExParser::parse("set nornu"),
        ExCommand::SetRelativeNumber(false)
    ));
}

// ---------------------------------------------------------------------------
// Range parsing tests
// ---------------------------------------------------------------------------

#[test]
fn test_parse_range_delete_absolute() {
    let cmd = ExParser::parse("1,5d");
    assert!(matches!(
        cmd,
        ExCommand::Delete {
            range: RangeSpec::Range(RangeBound::Absolute(1), RangeBound::Absolute(5))
        }
    ));
}

#[test]
fn test_parse_range_delete_whole() {
    let cmd = ExParser::parse("%d");
    assert!(matches!(
        cmd,
        ExCommand::Delete {
            range: RangeSpec::Whole
        }
    ));
}

#[test]
fn test_parse_range_delete_current_to_last() {
    let cmd = ExParser::parse(".,$d");
    assert!(matches!(
        cmd,
        ExCommand::Delete {
            range: RangeSpec::Range(RangeBound::Current, RangeBound::Last)
        }
    ));
}

#[test]
fn test_parse_range_delete_with_space() {
    let cmd = ExParser::parse("1,5 d");
    assert!(matches!(
        cmd,
        ExCommand::Delete {
            range: RangeSpec::Range(RangeBound::Absolute(1), RangeBound::Absolute(5))
        }
    ));
}

#[test]
fn test_parse_range_substitute_whole() {
    let cmd = ExParser::parse("%s/foo/bar/g");
    assert!(matches!(
        cmd,
        ExCommand::Substitute {
            range: RangeSpec::Whole,
            pattern,
            replacement,
            flags,
        } if pattern == "foo" && replacement == "bar" && flags == yvim_vim_search::SubstituteFlags::GLOBAL
    ));
}

#[test]
fn test_parse_range_substitute_current_line() {
    let cmd = ExParser::parse(".s/foo/bar/");
    assert!(matches!(
        cmd,
        ExCommand::Substitute {
            range: RangeSpec::Range(RangeBound::Current, RangeBound::Current),
            ..
        }
    ));
}

// ---------------------------------------------------------------------------
// Executor tests
// ---------------------------------------------------------------------------

struct TestUi {
    current_buffer: u64,
    current_line: usize,
    split_calls: Vec<yvim_ui::SplitDirection>,
    number: bool,
    relativenumber: bool,
    window_buffer_ids: Vec<u64>,
}

impl TestUi {
    fn new(buffer_id: u64) -> Self {
        Self {
            current_buffer: buffer_id,
            current_line: 0,
            split_calls: Vec::new(),
            number: true,
            relativenumber: false,
            window_buffer_ids: vec![buffer_id],
        }
    }
}

impl ExUi for TestUi {
    fn current_buffer_id(&self) -> u64 {
        self.current_buffer
    }

    fn set_current_buffer(&mut self, buffer_id: u64) {
        self.current_buffer = buffer_id;
    }

    fn current_line(&self) -> usize {
        self.current_line
    }

    fn split(&mut self, direction: yvim_ui::SplitDirection) {
        self.split_calls.push(direction);
        self.window_buffer_ids.push(self.current_buffer);
    }

    fn for_each_window_buffer_id(&mut self, f: &mut dyn FnMut(&mut u64)) {
        for id in &mut self.window_buffer_ids {
            f(id);
        }
    }

    fn for_each_window_options(&mut self, f: &mut dyn FnMut(&mut yvim_ui::WindowOptions)) {
        let mut opts = yvim_ui::WindowOptions::default();
        opts.number = self.number;
        opts.relativenumber = self.relativenumber;
        f(&mut opts);
        self.number = opts.number;
        self.relativenumber = opts.relativenumber;
    }
}

type ContextParts = (
    Vec<yvim_buffer::Buffer>,
    u64,
    TestUi,
    yvim_vim_engine::VimState,
    bool,
    bool,
    Option<String>,
);

fn make_context() -> ContextParts {
    let mut buf = yvim_buffer::Buffer::new(1);
    buf.set_text("one\ntwo\nthree\nfour\nfive");
    let buffers = vec![buf];
    let active_buffer = 1u64;
    let ui = TestUi::new(1);
    let vim = yvim_vim_engine::VimState::new();
    (buffers, active_buffer, ui, vim, false, false, None)
}

fn run_execute(parts: &mut ContextParts, cmd: &ExCommand) {
    let (buffers, active_buffer, ui, vim, should_quit, force_quit, message) = parts;
    let mut ctx = ExContext::new(
        buffers,
        active_buffer,
        ui,
        vim,
        should_quit,
        force_quit,
        message,
    );
    execute(&mut ctx, cmd);
}

#[test]
fn test_execute_write() {
    let mut parts = make_context();
    let path = std::env::temp_dir().join(format!("yvim_ex_write_{}.txt", std::process::id()));
    parts.0[0].set_path(&path);

    let cmd = ExCommand::Write { path: None };
    run_execute(&mut parts, &cmd);

    assert!(path.exists());
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "one\ntwo\nthree\nfour\nfive"
    );
    assert!(matches!(parts.6, Some(ref m) if m.contains("written")));
    assert!(!parts.0[0].dirty);

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_execute_write_quit() {
    let mut parts = make_context();
    let path = std::env::temp_dir().join(format!("yvim_ex_wq_{}.txt", std::process::id()));
    parts.0[0].set_path(&path);

    let cmd = ExCommand::WriteQuit { force: false };
    run_execute(&mut parts, &cmd);
    assert!(parts.4); // should_quit
    assert!(!parts.5); // force_quit
    assert!(path.exists());

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_execute_quit_dirty_blocked() {
    let mut parts = make_context();
    parts.0[0].mark_dirty();
    let cmd = ExCommand::Quit { force: false };
    run_execute(&mut parts, &cmd);
    assert!(!parts.4);
    assert!(matches!(parts.6, Some(ref m) if m.contains("No write since last change")));
}

#[test]
fn test_execute_quit_force() {
    let mut parts = make_context();
    parts.0[0].mark_dirty();
    let cmd = ExCommand::Quit { force: true };
    run_execute(&mut parts, &cmd);
    assert!(parts.4);
    assert!(parts.5);
}

#[test]
fn test_execute_edit() {
    let mut parts = make_context();
    let path = std::env::temp_dir().join(format!("yvim_ex_edit_{}.txt", std::process::id()));
    std::fs::write(&path, "alpha\nbeta\ngamma").unwrap();

    let cmd = ExCommand::Edit {
        path: Some(path.clone()),
    };
    run_execute(&mut parts, &cmd);

    assert_eq!(parts.0.len(), 2);
    assert_eq!(parts.1, 2); // active buffer
    assert_eq!(parts.2.current_buffer, 2);
    let new_buf = parts.0.iter().find(|b| b.id == 2).unwrap();
    assert_eq!(new_buf.to_text(), "alpha\nbeta\ngamma");
    assert!(matches!(parts.6, Some(ref m) if m.contains('3')));

    std::fs::remove_file(&path).ok();
}

#[test]
fn test_execute_split_and_vsplit() {
    let mut parts = make_context();

    run_execute(&mut parts, &ExCommand::Split { path: None });
    assert_eq!(parts.2.split_calls, vec![yvim_ui::SplitDirection::Vertical]);

    run_execute(&mut parts, &ExCommand::VSplit { path: None });
    assert_eq!(
        parts.2.split_calls,
        vec![
            yvim_ui::SplitDirection::Vertical,
            yvim_ui::SplitDirection::Horizontal
        ]
    );
}

#[test]
fn test_execute_buffer_delete() {
    let mut parts = make_context();
    let mut second = yvim_buffer::Buffer::new(2);
    second.set_text("second buffer");
    second.mark_clean();
    parts.0.push(second);
    parts.2.window_buffer_ids.push(2);

    let cmd = ExCommand::BufferDelete {
        id: Some(2),
        force: false,
    };
    run_execute(&mut parts, &cmd);

    assert_eq!(parts.0.len(), 1);
    assert_eq!(parts.0[0].id, 1);
    assert!(matches!(parts.6, Some(ref m) if m.contains("Buffer 2 deleted")));
}

#[test]
fn test_execute_buffer_delete_dirty_blocked() {
    let mut parts = make_context();
    parts.0[0].mark_dirty();
    let cmd = ExCommand::BufferDelete {
        id: None,
        force: false,
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0.len(), 1);
    assert!(matches!(parts.6, Some(ref m) if m.contains("No write since last change")));
}

#[test]
fn test_execute_buffer_next_and_previous() {
    let mut parts = make_context();
    let mut second = yvim_buffer::Buffer::new(2);
    second.set_text("second");
    parts.0.push(second);

    run_execute(&mut parts, &ExCommand::BufferNext);
    assert_eq!(parts.1, 2);
    assert_eq!(parts.2.current_buffer, 2);

    run_execute(&mut parts, &ExCommand::BufferPrevious);
    assert_eq!(parts.1, 1);
    assert_eq!(parts.2.current_buffer, 1);
}

#[test]
fn test_execute_set() {
    let mut parts = make_context();
    let cmd = ExCommand::Set {
        option: "shiftwidth".to_string(),
        value: Some("2".to_string()),
    };
    run_execute(&mut parts, &cmd);
    assert!(matches!(parts.6, Some(ref m) if m == "set shiftwidth=Some(\"2\")"));
}

#[test]
fn test_execute_set_number() {
    let mut parts = make_context();
    run_execute(&mut parts, &ExCommand::SetNumber(false));
    assert!(!parts.2.number);

    run_execute(&mut parts, &ExCommand::SetNumber(true));
    assert!(parts.2.number);
}

#[test]
fn test_execute_cd_and_pwd() {
    let _guard = CURRENT_DIR_LOCK.lock().unwrap();
    let mut parts = make_context();
    let original = std::env::current_dir().unwrap();
    let target = std::env::temp_dir();

    run_execute(
        &mut parts,
        &ExCommand::Cd {
            path: Some(target.clone()),
        },
    );
    assert_eq!(
        std::env::current_dir().unwrap().canonicalize().unwrap(),
        target.canonicalize().unwrap()
    );

    run_execute(&mut parts, &ExCommand::Pwd);
    let message = parts.6.as_ref().unwrap();
    assert!(message.contains(target.canonicalize().unwrap().to_string_lossy().as_ref()));

    std::env::set_current_dir(original).unwrap();
}

#[test]
fn test_execute_nohighlight() {
    let mut parts = make_context();
    run_execute(&mut parts, &ExCommand::NoHighlight);
    assert!(matches!(parts.6, Some(ref m) if m.contains("Search highlighting disabled")));
}

// ---------------------------------------------------------------------------
// Range / delete / substitute execution tests
// ---------------------------------------------------------------------------

#[test]
fn test_execute_delete_range_absolute() {
    let mut parts = make_context();
    let cmd = ExCommand::Delete {
        range: RangeSpec::Range(RangeBound::Absolute(2), RangeBound::Absolute(4)),
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "one\nfive");
    assert!(matches!(parts.6, Some(ref m) if m == "3 fewer lines"));
}

#[test]
fn test_execute_delete_whole_buffer() {
    let mut parts = make_context();
    let cmd = ExCommand::Delete {
        range: RangeSpec::Whole,
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "");
}

#[test]
fn test_execute_delete_current_line() {
    let mut parts = make_context();
    parts.2.current_line = 2; // line "three"
    let cmd = ExCommand::Delete {
        range: RangeSpec::Range(RangeBound::Current, RangeBound::Current),
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "one\ntwo\nfour\nfive");
}

#[test]
fn test_execute_substitute_current_line() {
    let mut parts = make_context();
    parts.2.current_line = 0; // "one"
    let cmd = ExCommand::Substitute {
        range: RangeSpec::Range(RangeBound::Current, RangeBound::Current),
        pattern: "one".to_string(),
        replacement: "uno".to_string(),
        flags: yvim_vim_search::SubstituteFlags::empty(),
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "uno\ntwo\nthree\nfour\nfive");
    assert!(matches!(parts.6, Some(ref m) if m.contains("1 substitution")));
}

#[test]
fn test_execute_substitute_global_range() {
    let mut parts = make_context();
    let cmd = ExCommand::Substitute {
        range: RangeSpec::Whole,
        pattern: "o".to_string(),
        replacement: "0".to_string(),
        flags: yvim_vim_search::SubstituteFlags::GLOBAL,
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "0ne\ntw0\nthree\nf0ur\nfive");
}

#[test]
fn test_execute_substitute_no_match() {
    let mut parts = make_context();
    let cmd = ExCommand::Substitute {
        range: RangeSpec::Whole,
        pattern: "xyz".to_string(),
        replacement: "abc".to_string(),
        flags: yvim_vim_search::SubstituteFlags::empty(),
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "one\ntwo\nthree\nfour\nfive");
    assert!(matches!(parts.6, Some(ref m) if m.contains("0 substitutions")));
}

// ---------------------------------------------------------------------------
// Additional parser edge-case tests
// ---------------------------------------------------------------------------

#[test]
fn test_parse_exit_aliases() {
    for input in ["x", "xit", "exi", "exit"] {
        assert!(matches!(
            ExParser::parse(input),
            ExCommand::WriteQuit { force: false }
        ));
        assert!(matches!(
            ExParser::parse(&format!("{}!", input)),
            ExCommand::WriteQuit { force: true }
        ));
    }
}

#[test]
fn test_parse_write_with_path() {
    assert_eq!(
        ExParser::parse("w /tmp/out.txt"),
        ExCommand::Write {
            path: Some(PathBuf::from("/tmp/out.txt"))
        }
    );
}

#[test]
fn test_parse_write_bang_with_path() {
    // :w! path parses as Write with the path; force is not represented in ExCommand.
    assert_eq!(
        ExParser::parse("w! /tmp/out.txt"),
        ExCommand::Write {
            path: Some(PathBuf::from("/tmp/out.txt"))
        }
    );
}

#[test]
fn test_parse_bang_with_space() {
    // Space between command and bang is currently parsed as a bang.
    assert!(matches!(
        ExParser::parse("q !"),
        ExCommand::Quit { force: true }
    ));
}

#[test]
fn test_parse_edit_bang() {
    // :e! parses the bang, but ExCommand::Edit has no force field.
    assert_eq!(ExParser::parse("e!"), ExCommand::Edit { path: None });
}

#[test]
fn test_parse_cd_without_path() {
    assert_eq!(ExParser::parse("cd"), ExCommand::Cd { path: None });
}

#[test]
fn test_parse_set_colon_separator() {
    assert!(matches!(
        ExParser::parse("set nu:1"),
        ExCommand::SetNumber(true)
    ));
    assert!(matches!(
        ExParser::parse("set rnu:false"),
        ExCommand::SetRelativeNumber(false)
    ));
}

#[test]
fn test_parse_set_query() {
    assert_eq!(ExParser::parse("set nu?"), ExCommand::NoOp);
}

#[test]
fn test_parse_set_unknown_option() {
    assert_eq!(
        ExParser::parse("set foobar"),
        ExCommand::Set {
            option: "foobar".to_string(),
            value: None,
        }
    );
}

#[test]
fn test_parse_set_empty_value() {
    assert!(matches!(
        ExParser::parse("set nu="),
        ExCommand::SetNumber(false)
    ));
}

#[test]
fn test_parse_range_single_line() {
    assert_eq!(
        ExParser::parse("3d"),
        ExCommand::Delete {
            range: RangeSpec::Range(RangeBound::Absolute(3), RangeBound::Absolute(3))
        }
    );
}

#[test]
fn test_parse_range_zero_rejected() {
    // Line 0 is not a valid 1-based line address.
    assert!(matches!(ExParser::parse("0d"), ExCommand::Unknown(s) if s == "0d"));
    assert!(matches!(
        ExParser::parse("0,5d"),
        ExCommand::Unknown(s) if s == "0,5d"
    ));
}

#[test]
fn test_parse_range_invalid_second_bound() {
    assert!(matches!(
        ExParser::parse("1,xd"),
        ExCommand::Unknown(s) if s == "1,xd"
    ));
}

#[test]
fn test_parse_range_missing_second_bound() {
    assert!(matches!(
        ExParser::parse("1,d"),
        ExCommand::Unknown(s) if s == "1,d"
    ));
}

#[test]
fn test_parse_range_whole_with_space() {
    assert_eq!(
        ExParser::parse("% d"),
        ExCommand::Delete {
            range: RangeSpec::Whole
        }
    );
}

#[test]
fn test_parse_range_with_leading_space() {
    assert_eq!(
        ExParser::parse("  1,5d"),
        ExCommand::Delete {
            range: RangeSpec::Range(RangeBound::Absolute(1), RangeBound::Absolute(5))
        }
    );
}

#[test]
fn test_parse_substitute_flags() {
    let cmd = ExParser::parse("s/foo/bar/c");
    assert!(matches!(
        cmd,
        ExCommand::Substitute { flags, .. }
        if flags == yvim_vim_search::SubstituteFlags::CONFIRM
    ));

    let cmd = ExParser::parse("s/foo/bar/i");
    assert!(matches!(
        cmd,
        ExCommand::Substitute { flags, .. }
        if flags == yvim_vim_search::SubstituteFlags::IGNORE_CASE
    ));

    let cmd = ExParser::parse("s/foo/bar/gci");
    assert!(matches!(
        cmd,
        ExCommand::Substitute { flags, .. }
        if flags == (
            yvim_vim_search::SubstituteFlags::GLOBAL
                | yvim_vim_search::SubstituteFlags::CONFIRM
                | yvim_vim_search::SubstituteFlags::IGNORE_CASE
        )
    ));
}

#[test]
fn test_parse_substitute_alternate_delimiter() {
    assert_eq!(
        ExParser::parse("s#foo#bar#g"),
        ExCommand::Substitute {
            range: RangeSpec::Range(RangeBound::Current, RangeBound::Current),
            pattern: "foo".to_string(),
            replacement: "bar".to_string(),
            flags: yvim_vim_search::SubstituteFlags::GLOBAL,
        }
    );
}

#[test]
fn test_parse_substitute_incomplete() {
    assert!(matches!(
        ExParser::parse("s/foo"),
        ExCommand::Unknown(s) if s == "s/foo"
    ));
}

#[test]
fn test_parse_substitute_full_word() {
    assert_eq!(
        ExParser::parse("substitute/foo/bar/"),
        ExCommand::Substitute {
            range: RangeSpec::Range(RangeBound::Current, RangeBound::Current),
            pattern: "foo".to_string(),
            replacement: "bar".to_string(),
            flags: yvim_vim_search::SubstituteFlags::empty(),
        }
    );
}

#[test]
fn test_parse_leading_colon_is_unknown() {
    // The parser expects input without the leading colon.
    assert!(matches!(ExParser::parse(":w"), ExCommand::Unknown(s) if s == ":w"));
}

#[test]
fn test_parse_multiple_spaces() {
    assert_eq!(
        ExParser::parse("  w   /tmp/out.txt"),
        ExCommand::Write {
            path: Some(PathBuf::from("/tmp/out.txt"))
        }
    );
}

#[test]
fn test_parse_unknown_with_range() {
    assert!(matches!(
        ExParser::parse("1,2notacommand"),
        ExCommand::Unknown(s) if s == "1,2notacommand"
    ));
}

// ---------------------------------------------------------------------------
// ExContext tests
// ---------------------------------------------------------------------------

#[test]
fn test_context_current_buffer_lookup() {
    let mut buf = yvim_buffer::Buffer::new(7);
    buf.set_text("context");
    let mut buffers = vec![buf];
    let mut active_buffer = 7u64;
    let mut ui = TestUi::new(7);
    let mut vim = yvim_vim_engine::VimState::new();
    let mut should_quit = false;
    let mut force_quit = false;
    let mut message = None;
    let mut ctx = ExContext::new(
        &mut buffers,
        &mut active_buffer,
        &mut ui,
        &mut vim,
        &mut should_quit,
        &mut force_quit,
        &mut message,
    );
    assert_eq!(ctx.current_buffer_id(), 7);
    assert_eq!(ctx.current_buffer().unwrap().id, 7);
    assert_eq!(ctx.current_buffer_mut().unwrap().to_text(), "context");
    assert_eq!(ctx.next_buffer_id(), 8);
}

#[test]
fn test_context_next_buffer_id_empty() {
    let mut buffers: Vec<yvim_buffer::Buffer> = Vec::new();
    let mut active_buffer = 0u64;
    let mut ui = TestUi::new(0);
    let mut vim = yvim_vim_engine::VimState::new();
    let mut should_quit = false;
    let mut force_quit = false;
    let mut message = None;
    let ctx = ExContext::new(
        &mut buffers,
        &mut active_buffer,
        &mut ui,
        &mut vim,
        &mut should_quit,
        &mut force_quit,
        &mut message,
    );
    assert_eq!(ctx.next_buffer_id(), 1);
}

// ---------------------------------------------------------------------------
// Additional executor tests
// ---------------------------------------------------------------------------

#[test]
fn test_execute_write_to_path() {
    let mut parts = make_context();
    let path = std::env::temp_dir().join(format!("yvim_ex_write_path_{}.txt", std::process::id()));
    let cmd = ExCommand::Write {
        path: Some(path.clone()),
    };
    run_execute(&mut parts, &cmd);
    assert!(path.exists());
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "one\ntwo\nthree\nfour\nfive"
    );
    assert_eq!(parts.0[0].path, Some(path.clone()));
    assert!(!parts.0[0].dirty);
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_execute_write_failure() {
    let mut parts = make_context();
    let path = std::env::temp_dir()
        .join("does_not_exist")
        .join(format!("yvim_ex_write_fail_{}.txt", std::process::id()));
    let cmd = ExCommand::Write {
        path: Some(path.clone()),
    };
    run_execute(&mut parts, &cmd);
    assert!(!path.exists());
    assert!(matches!(parts.6, Some(ref m) if m.starts_with("E45:")));
}

#[test]
fn test_execute_write_no_buffer() {
    let mut buffers: Vec<yvim_buffer::Buffer> = Vec::new();
    let mut active_buffer = 0u64;
    let mut ui = TestUi::new(0);
    let mut vim = yvim_vim_engine::VimState::new();
    let mut should_quit = false;
    let mut force_quit = false;
    let mut message = None;
    let mut ctx = ExContext::new(
        &mut buffers,
        &mut active_buffer,
        &mut ui,
        &mut vim,
        &mut should_quit,
        &mut force_quit,
        &mut message,
    );
    execute(&mut ctx, &ExCommand::Write { path: None });
    assert!(matches!(message, Some(ref m) if m == "E85: No buffer"));
}

#[test]
fn test_execute_edit_without_path_no_buffer_path() {
    let mut parts = make_context();
    parts.0[0].path = None;
    run_execute(&mut parts, &ExCommand::Edit { path: None });
    assert!(parts.6.is_none());
}

#[test]
fn test_execute_re_edit() {
    let mut parts = make_context();
    let path = std::env::temp_dir().join(format!("yvim_ex_reedit_{}.txt", std::process::id()));
    std::fs::write(&path, "reloaded\ncontent").unwrap();
    parts.0[0].set_path(&path);
    parts.0[0].set_text("modified");
    run_execute(&mut parts, &ExCommand::Edit { path: None });
    assert_eq!(parts.0[0].to_text(), "reloaded\ncontent");
    assert!(matches!(parts.6, Some(ref m) if m.contains("re-edited")));
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_execute_edit_failure_directory() {
    let mut parts = make_context();
    let dir = std::env::temp_dir().join(format!("yvim_ex_edit_dir_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).unwrap();
    let cmd = ExCommand::Edit {
        path: Some(dir.clone()),
    };
    run_execute(&mut parts, &cmd);
    assert!(matches!(parts.6, Some(ref m) if m.starts_with("E212:")));
    std::fs::remove_dir(&dir).ok();
}

#[test]
fn test_execute_split_with_missing_path() {
    let mut parts = make_context();
    let path =
        std::env::temp_dir().join(format!("yvim_ex_split_missing_{}.txt", std::process::id()));
    // Ensure file does not exist.
    let _ = std::fs::remove_file(&path);
    let cmd = ExCommand::Split {
        path: Some(path.clone()),
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.2.split_calls, vec![yvim_ui::SplitDirection::Vertical]);
    // Buffer::from_file creates an empty buffer for a missing path.
    assert_eq!(parts.0.len(), 2);
    assert_eq!(parts.2.current_buffer, 2);
}

#[test]
fn test_execute_vsplit_with_directory_path() {
    let mut parts = make_context();
    let dir = std::env::temp_dir().join(format!("yvim_ex_vsplit_dir_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).unwrap();
    let cmd = ExCommand::VSplit {
        path: Some(dir.clone()),
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(
        parts.2.split_calls,
        vec![yvim_ui::SplitDirection::Horizontal]
    );
    // Directory cannot be opened as a buffer, so no new buffer is pushed.
    assert_eq!(parts.0.len(), 1);
    std::fs::remove_dir(&dir).ok();
}

#[test]
fn test_execute_buffer_delete_current() {
    let mut parts = make_context();
    parts.0[0].mark_clean();
    let cmd = ExCommand::BufferDelete {
        id: None,
        force: false,
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0.len(), 0);
    assert_eq!(parts.1, 0);
    assert_eq!(parts.2.current_buffer, 0);
}

#[test]
fn test_execute_buffer_delete_force_dirty() {
    let mut parts = make_context();
    parts.0[0].mark_dirty();
    let cmd = ExCommand::BufferDelete {
        id: None,
        force: true,
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0.len(), 0);
}

#[test]
fn test_execute_buffer_delete_not_found() {
    let mut parts = make_context();
    let cmd = ExCommand::BufferDelete {
        id: Some(99),
        force: false,
    };
    run_execute(&mut parts, &cmd);
    // Current behavior: silently does nothing when the buffer id is not found.
    assert_eq!(parts.0.len(), 1);
}

#[test]
fn test_execute_buffer_next_wrap() {
    let mut parts = make_context();
    let mut second = yvim_buffer::Buffer::new(2);
    second.set_text("second");
    parts.0.push(second);
    parts.2.set_current_buffer(2);
    parts.1 = 2;
    run_execute(&mut parts, &ExCommand::BufferNext);
    assert_eq!(parts.1, 1);
    assert_eq!(parts.2.current_buffer, 1);
}

#[test]
fn test_execute_buffer_previous_wrap_from_first() {
    let mut parts = make_context();
    let mut second = yvim_buffer::Buffer::new(2);
    second.set_text("second");
    let mut third = yvim_buffer::Buffer::new(3);
    third.set_text("third");
    parts.0.push(second);
    parts.0.push(third);
    run_execute(&mut parts, &ExCommand::BufferPrevious);
    assert_eq!(parts.1, 3);
    assert_eq!(parts.2.current_buffer, 3);
}

#[test]
fn test_execute_buffer_next_previous_empty() {
    let mut buffers: Vec<yvim_buffer::Buffer> = Vec::new();
    let mut active_buffer = 0u64;
    let mut ui = TestUi::new(0);
    let mut vim = yvim_vim_engine::VimState::new();
    let mut should_quit = false;
    let mut force_quit = false;
    let mut message = None;
    {
        let mut ctx = ExContext::new(
            &mut buffers,
            &mut active_buffer,
            &mut ui,
            &mut vim,
            &mut should_quit,
            &mut force_quit,
            &mut message,
        );
        execute(&mut ctx, &ExCommand::BufferNext);
        execute(&mut ctx, &ExCommand::BufferPrevious);
    }
    assert!(buffers.is_empty());
}

#[test]
fn test_execute_set_no_value() {
    let mut parts = make_context();
    let cmd = ExCommand::Set {
        option: "foo".to_string(),
        value: None,
    };
    run_execute(&mut parts, &cmd);
    assert!(matches!(parts.6, Some(ref m) if m == "set foo=None"));
}

#[test]
fn test_execute_relative_number() {
    let mut parts = make_context();
    run_execute(&mut parts, &ExCommand::SetRelativeNumber(true));
    assert!(parts.2.relativenumber);
    run_execute(&mut parts, &ExCommand::SetRelativeNumber(false));
    assert!(!parts.2.relativenumber);
}

#[test]
fn test_execute_cd_no_path() {
    let _guard = CURRENT_DIR_LOCK.lock().unwrap();
    let original = std::env::current_dir().unwrap();
    let mut parts = make_context();
    run_execute(&mut parts, &ExCommand::Cd { path: None });
    assert_eq!(std::env::current_dir().unwrap(), original);
}

#[test]
fn test_execute_no_op_and_unknown() {
    let mut parts = make_context();
    run_execute(&mut parts, &ExCommand::NoOp);
    assert!(parts.6.is_none());
    run_execute(&mut parts, &ExCommand::Unknown("xyz".to_string()));
    assert!(matches!(parts.6, Some(ref m) if m.contains("E492:") && m.contains("xyz")));
}

#[test]
fn test_execute_messages_for_list_commands() {
    let mut parts = make_context();
    for cmd in [
        ExCommand::Buffers,
        ExCommand::Marks,
        ExCommand::Jumps,
        ExCommand::Registers,
        ExCommand::Undolist,
    ] {
        run_execute(&mut parts, &cmd);
        assert!(parts.6.as_ref().unwrap().contains("Use :"));
    }
}

// ---------------------------------------------------------------------------
// Range execution edge cases
// ---------------------------------------------------------------------------

#[test]
fn test_execute_delete_range_reversed() {
    let mut parts = make_context();
    let cmd = ExCommand::Delete {
        range: RangeSpec::Range(RangeBound::Absolute(4), RangeBound::Absolute(2)),
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "one\nfive");
    assert!(matches!(parts.6, Some(ref m) if m == "3 fewer lines"));
}

#[test]
fn test_execute_delete_range_out_of_bounds() {
    let mut parts = make_context();
    let cmd = ExCommand::Delete {
        range: RangeSpec::Range(RangeBound::Absolute(10), RangeBound::Absolute(20)),
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "one\ntwo\nthree\nfour\n");
    assert!(matches!(parts.6, Some(ref m) if m == "1 fewer lines"));
}

#[test]
fn test_execute_delete_last_line() {
    let mut parts = make_context();
    let cmd = ExCommand::Delete {
        range: RangeSpec::Range(RangeBound::Absolute(5), RangeBound::Absolute(5)),
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "one\ntwo\nthree\nfour\n");
}

#[test]
fn test_execute_delete_empty_buffer() {
    let buf = yvim_buffer::Buffer::new(1);
    let mut buffers = vec![buf];
    let mut active_buffer = 1u64;
    let mut ui = TestUi::new(1);
    let mut vim = yvim_vim_engine::VimState::new();
    let mut should_quit = false;
    let mut force_quit = false;
    let mut message = None;
    let mut ctx = ExContext::new(
        &mut buffers,
        &mut active_buffer,
        &mut ui,
        &mut vim,
        &mut should_quit,
        &mut force_quit,
        &mut message,
    );
    execute(
        &mut ctx,
        &ExCommand::Delete {
            range: RangeSpec::Range(RangeBound::Current, RangeBound::Current),
        },
    );
    assert_eq!(buffers[0].to_text(), "");
    assert!(matches!(message, Some(ref m) if m == "1 fewer lines"));
}

#[test]
fn test_execute_delete_no_buffer() {
    let mut buffers: Vec<yvim_buffer::Buffer> = Vec::new();
    let mut active_buffer = 0u64;
    let mut ui = TestUi::new(0);
    let mut vim = yvim_vim_engine::VimState::new();
    let mut should_quit = false;
    let mut force_quit = false;
    let mut message = None;
    let mut ctx = ExContext::new(
        &mut buffers,
        &mut active_buffer,
        &mut ui,
        &mut vim,
        &mut should_quit,
        &mut force_quit,
        &mut message,
    );
    execute(
        &mut ctx,
        &ExCommand::Delete {
            range: RangeSpec::Range(RangeBound::Current, RangeBound::Current),
        },
    );
    assert!(matches!(message, Some(ref m) if m == "E85: No buffer"));
}

#[test]
fn test_execute_substitute_flags() {
    let mut parts = make_context();
    let cmd = ExCommand::Substitute {
        range: RangeSpec::Whole,
        pattern: "O".to_string(),
        replacement: "0".to_string(),
        flags: yvim_vim_search::SubstituteFlags::IGNORE_CASE,
    };
    run_execute(&mut parts, &cmd);
    assert_eq!(parts.0[0].to_text(), "0ne\ntwo\nthree\nfour\nfive");
    assert!(matches!(parts.6, Some(ref m) if m.contains("1 substitution")));
}

#[test]
fn test_execute_substitute_reversed_range() {
    let mut parts = make_context();
    let cmd = ExCommand::Substitute {
        range: RangeSpec::Range(RangeBound::Absolute(4), RangeBound::Absolute(2)),
        pattern: "o".to_string(),
        replacement: "0".to_string(),
        flags: yvim_vim_search::SubstituteFlags::empty(),
    };
    run_execute(&mut parts, &cmd);
    // First occurrence in lines 2-4 (0-based 1-3) is in "two".
    assert_eq!(parts.0[0].to_text(), "one\ntw0\nthree\nfour\nfive");
}

#[test]
fn test_execute_substitute_out_of_bounds() {
    let mut parts = make_context();
    let cmd = ExCommand::Substitute {
        range: RangeSpec::Range(RangeBound::Absolute(10), RangeBound::Absolute(12)),
        pattern: "o".to_string(),
        replacement: "0".to_string(),
        flags: yvim_vim_search::SubstituteFlags::GLOBAL,
    };
    run_execute(&mut parts, &cmd);
    // Clamped to last line; "five" has no 'o'.
    assert_eq!(parts.0[0].to_text(), "one\ntwo\nthree\nfour\nfive");
    assert!(matches!(parts.6, Some(ref m) if m.contains("0 substitutions")));
}

#[test]
fn test_execute_substitute_no_buffer() {
    let mut buffers: Vec<yvim_buffer::Buffer> = Vec::new();
    let mut active_buffer = 0u64;
    let mut ui = TestUi::new(0);
    let mut vim = yvim_vim_engine::VimState::new();
    let mut should_quit = false;
    let mut force_quit = false;
    let mut message = None;
    let mut ctx = ExContext::new(
        &mut buffers,
        &mut active_buffer,
        &mut ui,
        &mut vim,
        &mut should_quit,
        &mut force_quit,
        &mut message,
    );
    execute(
        &mut ctx,
        &ExCommand::Substitute {
            range: RangeSpec::Range(RangeBound::Current, RangeBound::Current),
            pattern: "a".to_string(),
            replacement: "b".to_string(),
            flags: yvim_vim_search::SubstituteFlags::empty(),
        },
    );
    assert!(matches!(message, Some(ref m) if m == "E85: No buffer"));
}

// ---------------------------------------------------------------------------
// Parser property tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod prop_tests {
    use super::*;
    use quickcheck::{TestResult, quickcheck};

    #[test]
    fn prop_whitespace_input_is_noop() {
        fn prop(s: String) -> bool {
            if s.trim().is_empty() {
                matches!(ExParser::parse(&s), ExCommand::NoOp)
            } else {
                true
            }
        }
        quickcheck(prop as fn(String) -> bool);
    }

    #[test]
    fn prop_parse_set_number_value() {
        fn prop(val: String) -> TestResult {
            let val = val.trim();
            // parse_set treats a trailing '?' as a query, not a value assignment.
            if val.ends_with('?') {
                return TestResult::discard();
            }
            let input = format!("set nu={}", val);
            let parsed = ExParser::parse(&input);
            let expected = ExCommand::SetNumber(matches!(val, "1" | "true" | "yes" | "on"));
            TestResult::from_bool(parsed == expected)
        }
        quickcheck(prop as fn(String) -> TestResult);
    }

    #[test]
    fn prop_parse_absolute_range_line_number() {
        fn prop(n: u64) -> TestResult {
            if n == 0 {
                return TestResult::discard();
            }
            let input = format!("{}d", n);
            let parsed = ExParser::parse(&input);
            TestResult::from_bool(matches!(
                parsed,
                ExCommand::Delete {
                    range: RangeSpec::Range(RangeBound::Absolute(a), RangeBound::Absolute(b))
                } if a == n && b == n
            ))
        }
        quickcheck(prop as fn(u64) -> TestResult);
    }
}
