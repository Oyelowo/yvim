//! yvim — World-class Neovim-like terminal editor built entirely in Rust.

use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

mod editor;
use editor::*;

fn main() -> io::Result<()> {
    tracing_subscriber::fmt::init();

    let mut editor = Editor::new();

    // Load file from CLI args
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(filename) = args.first() {
        let path = PathBuf::from(filename);
        let buf = yvim_buffer::Buffer::from_file(1, &path).unwrap_or_else(|_| {
            let mut b = yvim_buffer::Buffer::new(1);
            b.set_path(&path);
            b.name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "[No Name]".to_string());
            b
        });
        editor.buffers.push(buf);
    } else {
        editor.buffers.push(yvim_buffer::Buffer::new(1));
    }
    if let Some(first_id) = editor.buffers.first().map(|b| b.id) {
        editor.refresh_syntax(first_id);
        editor.lsp_did_open(first_id);
    }

    // Initialize terminal
    let mut terminal = yvim_terminal::Terminal::new()?;
    let (term_w, term_h) = terminal.size()?;

    // Setup UI (reserve last row for command line)
    let mut ui = yvim_ui::UIManager::new();
    ui.resize_all(term_w, term_h.saturating_sub(1));

    // Show the startup dashboard when no file was requested.
    if args.is_empty() {
        editor.show_startup_dashboard(&ui);
    }

    // Assign initial buffer to the first window
    {
        let tab = ui.current_tab_mut();
        let win = tab.current_window_mut();
        win.buffer_id = editor.buffers[0].id;
    }

    // Setup event loop
    let mut event_loop = yvim_event_loop::EventLoop::new();

    // Setup vim engine
    let mut vim = yvim_vim_engine::VimState::new();

    // Setup renderer
    let mut grid = yvim_renderer::Grid::new(term_w, term_h);

    // Initial render
    editor.draw(&mut grid, &ui, &vim);
    render_to_terminal(&mut terminal, &grid)?;

    // Event loop
    let sender = event_loop.sender();
    let redraw = event_loop.redraw_handle();

    // Periodic overlay timer: drives which-key delayed display and notification expiry.
    let overlay_timer = event_loop.schedule_interval(Duration::from_millis(50));

    // Input thread
    std::thread::spawn(move || {
        let mut term = yvim_terminal::Terminal::new().unwrap();
        loop {
            match term.read_event() {
                Ok(Some(ev)) => {
                    if let Some(event) = yvim_event_loop::convert_terminal_event(ev) {
                        let _ = sender.send(event);
                    }
                }
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(1)),
                Err(_) => break,
            }
        }
    });

    // Main loop
    event_loop.run(|event| {
        match event {
            yvim_event_loop::Event::Timer(id) if id == overlay_timer => {
                let now = Instant::now();
                if editor.which_key.check_show(now) {
                    redraw.request();
                }
                if editor.which_key.check_hide(now) {
                    redraw.request();
                }
                let before = editor.notifications.len();
                editor.notifications.prune_expired();
                if editor.notifications.len() != before {
                    redraw.request();
                }
            }
            yvim_event_loop::Event::Key(key) => {
                editor.handle_key(key, &mut vim, &mut ui);
                redraw.request();
            }
            yvim_event_loop::Event::Resize { width, height } => {
                grid.resize(width, height);
                ui.resize_all(width, height.saturating_sub(1));
                editor.resize_terminals(&ui);
                redraw.request();
            }
            yvim_event_loop::Event::Redraw => {
                editor.draw(&mut grid, &ui, &vim);
                let _ = render_to_terminal(&mut terminal, &grid);
                grid.swap();
            }
            yvim_event_loop::Event::Idle if editor.poll_terminals() => {
                redraw.request();
            }
            yvim_event_loop::Event::Idle => {}
            yvim_event_loop::Event::ProcessOutput { id, data } => {
                if let Some(term) = editor.terminal_manager.get_mut(id) {
                    term.process_output(&data);
                    redraw.request();
                }
            }
            yvim_event_loop::Event::ProcessExit { id, status } => {
                editor.message = Some(format!("Terminal {id} exited with status {status}"));
                redraw.request();
            }
            yvim_event_loop::Event::Mouse(mouse) => {
                editor.handle_mouse(mouse, &mut vim, &mut ui);
                redraw.request();
            }
            yvim_event_loop::Event::Paste(text) => {
                editor.handle_paste(&text, &mut vim, &mut ui);
                redraw.request();
            }
            _ => {}
        }
        if editor.quit_requested {
            std::ops::ControlFlow::Break(())
        } else {
            std::ops::ControlFlow::Continue(())
        }
    })?;

    Ok(())
}

fn render_to_terminal(
    terminal: &mut yvim_terminal::Terminal,
    grid: &yvim_renderer::Grid,
) -> io::Result<()> {
    use yvim_renderer::*;
    let mut batch = RenderBatch::new();
    render_grid_diff(grid, &mut batch);
    terminal.write(batch.as_str().as_bytes());
    terminal.flush()
}
