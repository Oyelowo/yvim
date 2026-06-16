use crate::commands::*;
use crate::context::*;
use std::path::PathBuf;

pub fn execute(ctx: &mut ExContext, cmd: &ExCommand) {
    match cmd {
        ExCommand::Write { path } => cmd_write(ctx, path.as_ref()),
        ExCommand::WriteQuit { force } => cmd_write_quit(ctx, *force),
        ExCommand::Quit { force } => cmd_quit(ctx, *force),
        ExCommand::Edit { path } => cmd_edit(ctx, path.as_ref()),
        ExCommand::Split { path } => cmd_split(ctx, path.as_ref()),
        ExCommand::VSplit { path } => cmd_vsplit(ctx, path.as_ref()),
        ExCommand::BufferDelete { id, force } => cmd_buffer_delete(ctx, *id, *force),
        ExCommand::BufferNext => cmd_buffer_next(ctx),
        ExCommand::BufferPrevious => cmd_buffer_previous(ctx),
        ExCommand::Set { option, value } => cmd_set(ctx, option, value.as_ref()),
        ExCommand::SetNumber(v) => cmd_set_number(ctx, *v),
        ExCommand::SetRelativeNumber(v) => cmd_set_relative_number(ctx, *v),
        ExCommand::Buffers => *ctx.message = Some("Use :ls in main editor".to_string()),
        ExCommand::Marks => *ctx.message = Some("Use :marks in main editor".to_string()),
        ExCommand::Jumps => *ctx.message = Some("Use :jumps in main editor".to_string()),
        ExCommand::Registers => *ctx.message = Some("Use :registers in main editor".to_string()),
        ExCommand::Pwd => {
            let pwd = std::env::current_dir()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_else(|_| "Unknown".to_string());
            *ctx.message = Some(pwd);
        }
        ExCommand::Undolist => *ctx.message = Some("Use :undolist in main editor".to_string()),
        ExCommand::Cd { path } => {
            if let Some(p) = path {
                let _ = std::env::set_current_dir(p);
            }
        }
        ExCommand::NoHighlight => {
            *ctx.message = Some("Search highlighting disabled".to_string());
        }
        ExCommand::Delete { range } => cmd_delete(ctx, range),
        ExCommand::Substitute {
            range,
            pattern,
            replacement,
            flags,
        } => cmd_substitute(ctx, range, pattern, replacement, *flags),
        ExCommand::NoOp => {}
        ExCommand::Unknown(s) => {
            *ctx.message = Some(format!("E492: Not an editor command: {}", s));
        }
    }
}

fn cmd_write(ctx: &mut ExContext, path: Option<&PathBuf>) {
    let Some(buf) = ctx.current_buffer_mut() else {
        *ctx.message = Some("E85: No buffer".to_string());
        return;
    };

    if let Some(path) = path {
        // Write to specific path
        let content = buf.rope.to_string();
        match std::fs::write(path, content) {
            Ok(()) => {
                buf.path = Some(path.clone());
                buf.name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "[No Name]".to_string());
                buf.dirty = false;
                *ctx.message = Some(format!("\"{}\" written", path.display()));
            }
            Err(e) => *ctx.message = Some(format!("E45: {}", e)),
        }
    } else {
        // Write current buffer to its path
        if buf.path.is_some() {
            match buf.save() {
                Ok(()) => {
                    buf.dirty = false;
                    let name = buf.name.clone();
                    *ctx.message = Some(format!("\"{}\" written", name));
                }
                Err(e) => *ctx.message = Some(format!("E45: {}", e)),
            }
        } else {
            *ctx.message = Some("E37: No file name".to_string());
        }
    }
}

fn cmd_write_quit(ctx: &mut ExContext, force: bool) {
    cmd_write(ctx, None);
    cmd_quit(ctx, force);
}

fn cmd_quit(ctx: &mut ExContext, force: bool) {
    let dirty = ctx.current_buffer().map(|b| b.dirty).unwrap_or(false);
    if dirty && !force {
        *ctx.message = Some("E37: No write since last change (add ! to override)".to_string());
        return;
    }
    *ctx.should_quit = true;
    *ctx.force_quit = force;
}

fn cmd_edit(ctx: &mut ExContext, path: Option<&PathBuf>) {
    if let Some(path) = path {
        let id = ctx.next_buffer_id();
        match yvim_buffer::Buffer::from_file(id, path) {
            Ok(mut buf) => {
                buf.id = id;
                *ctx.active_buffer = id;
                ctx.buffers.push(buf);
                ctx.ui.set_current_buffer(id);
                *ctx.message = Some(format!(
                    "\"{}\" {}",
                    path.display(),
                    ctx.buffers.last().unwrap().line_count()
                ));
            }
            Err(e) => *ctx.message = Some(format!("E212: Can't open file for writing: {}", e)),
        }
    } else {
        // Re-edit current file
        if let Some(buf) = ctx.current_buffer()
            && let Some(ref path) = buf.path
        {
            let id = buf.id;
            let path = path.clone();
            match yvim_buffer::Buffer::from_file(id, &path) {
                Ok(new_buf) => {
                    if let Some(idx) = ctx.buffers.iter().position(|b| b.id == id) {
                        ctx.buffers[idx] = new_buf;
                    }
                    *ctx.message = Some(format!("\"{}\" re-edited", path.display()));
                }
                Err(e) => *ctx.message = Some(format!("E212: {}", e)),
            }
        }
    }
}

fn cmd_split(ctx: &mut ExContext, path: Option<&PathBuf>) {
    let next_id = ctx.next_buffer_id();
    ctx.ui.split(yvim_ui::SplitDirection::Vertical);
    if let Some(path) = path
        && let Ok(buf) = yvim_buffer::Buffer::from_file(next_id, path)
    {
        ctx.buffers.push(buf);
        ctx.ui.set_current_buffer(next_id);
    }
}

fn cmd_vsplit(ctx: &mut ExContext, path: Option<&PathBuf>) {
    let next_id = ctx.next_buffer_id();
    ctx.ui.split(yvim_ui::SplitDirection::Horizontal);
    if let Some(path) = path
        && let Ok(buf) = yvim_buffer::Buffer::from_file(next_id, path)
    {
        ctx.buffers.push(buf);
        ctx.ui.set_current_buffer(next_id);
    }
}

fn cmd_buffer_delete(ctx: &mut ExContext, id: Option<u64>, force: bool) {
    let buf_id = id.unwrap_or_else(|| ctx.current_buffer_id());
    if let Some(idx) = ctx.buffers.iter().position(|b| b.id == buf_id) {
        if ctx.buffers[idx].dirty && !force {
            *ctx.message = Some("E89: No write since last change for buffer".to_string());
            return;
        }
        ctx.buffers.remove(idx);
        // Switch windows using this buffer to another buffer
        let fallback = ctx.buffers.first().map(|b| b.id).unwrap_or(0);
        ctx.ui.for_each_window_buffer_id(&mut |bid| {
            if *bid == buf_id {
                *bid = fallback;
            }
        });
        if *ctx.active_buffer == buf_id {
            *ctx.active_buffer = fallback;
        }
        ctx.ui.set_current_buffer(fallback);
        *ctx.message = Some(format!("Buffer {} deleted", buf_id));
    }
}

fn cmd_buffer_next(ctx: &mut ExContext) {
    if ctx.buffers.is_empty() {
        return;
    }
    let current = ctx.current_buffer_id();
    if let Some(idx) = ctx.buffers.iter().position(|b| b.id == current) {
        let next_idx = (idx + 1) % ctx.buffers.len();
        let next_id = ctx.buffers[next_idx].id;
        ctx.ui.set_current_buffer(next_id);
        *ctx.active_buffer = next_id;
    }
}

fn cmd_buffer_previous(ctx: &mut ExContext) {
    if ctx.buffers.is_empty() {
        return;
    }
    let current = ctx.current_buffer_id();
    if let Some(idx) = ctx.buffers.iter().position(|b| b.id == current) {
        let prev_idx = idx.checked_sub(1).unwrap_or(ctx.buffers.len() - 1);
        let prev_id = ctx.buffers[prev_idx].id;
        ctx.ui.set_current_buffer(prev_id);
        *ctx.active_buffer = prev_id;
    }
}

fn cmd_set(ctx: &mut ExContext, option: &str, value: Option<&String>) {
    // For now, just acknowledge
    *ctx.message = Some(format!("set {}={:?}", option, value));
}

fn cmd_set_number(ctx: &mut ExContext, enabled: bool) {
    ctx.ui
        .for_each_window_options(&mut |opts| opts.number = enabled);
}

fn cmd_set_relative_number(ctx: &mut ExContext, enabled: bool) {
    ctx.ui
        .for_each_window_options(&mut |opts| opts.relativenumber = enabled);
}

fn resolve_range(range: &RangeSpec, current_line: usize, last_line: usize) -> (usize, usize) {
    let resolve = |bound: &RangeBound| match bound {
        RangeBound::Current => current_line,
        RangeBound::Last => last_line,
        RangeBound::Absolute(n) => n.saturating_sub(1) as usize,
    };

    match range {
        RangeSpec::Whole => (0, last_line),
        RangeSpec::Range(start, end) => {
            let mut s = resolve(start);
            let mut e = resolve(end);
            if s > e {
                std::mem::swap(&mut s, &mut e);
            }
            (s.min(last_line), e.min(last_line))
        }
    }
}

fn cmd_delete(ctx: &mut ExContext, range: &RangeSpec) {
    let current_line = ctx.ui.current_line();
    let Some(buf) = ctx.current_buffer_mut() else {
        *ctx.message = Some("E85: No buffer".to_string());
        return;
    };
    let last_line = buf.line_count().saturating_sub(1);
    let (start, end) = resolve_range(range, current_line, last_line);
    let start_char = buf.line_to_char(start);
    let end_char = buf.line_to_char(end + 1).min(buf.len());
    let count = end.saturating_sub(start) + 1;
    buf.delete_range(start_char, end_char);
    *ctx.message = Some(format!("{} fewer lines", count));
}

fn cmd_substitute(
    ctx: &mut ExContext,
    range: &RangeSpec,
    pattern: &str,
    replacement: &str,
    flags: yvim_vim_search::SubstituteFlags,
) {
    let current_line = ctx.ui.current_line();
    let Some(buf) = ctx.current_buffer_mut() else {
        *ctx.message = Some("E85: No buffer".to_string());
        return;
    };
    let mut state =
        yvim_vim_search::SubstituteState::new(pattern.to_string(), replacement.to_string());
    state.flags = flags;

    let last_line = buf.line_count().saturating_sub(1);
    let (start, end) = resolve_range(range, current_line, last_line);
    let start_char = buf.line_to_char(start);
    let end_char = buf.line_to_char(end + 1).min(buf.len());

    let text = buf.slice(start_char, end_char).to_string();
    let (new_text, count) = state.substitute(&text);
    buf.replace(start_char, end_char, &new_text);

    let line_count = end.saturating_sub(start) + 1;
    *ctx.message = Some(format!(
        "{} substitution{} on {} line{}",
        count,
        if count == 1 { "" } else { "s" },
        line_count,
        if line_count == 1 { "" } else { "s" }
    ));
}
