/// Minimal UI abstraction used by the Ex command executor.
///
/// `yvim_ui::UIManager` implements this trait, but tests can provide a
/// lightweight fake implementation to avoid constructing a full UI tree.
pub trait ExUi {
    /// Return the buffer id displayed in the current window.
    fn current_buffer_id(&self) -> u64;

    /// Switch the current window to display `buffer_id`.
    fn set_current_buffer(&mut self, buffer_id: u64);

    /// Return the current cursor line (0-based) in the current window.
    fn current_line(&self) -> usize;

    /// Split the current window.
    fn split(&mut self, direction: yvim_ui::SplitDirection);

    /// Apply `f` to every window's buffer id.
    fn for_each_window_buffer_id(&mut self, f: &mut dyn FnMut(&mut u64));

    /// Apply `f` to every window's options.
    fn for_each_window_options(&mut self, f: &mut dyn FnMut(&mut yvim_ui::WindowOptions));
}

impl ExUi for yvim_ui::UIManager {
    fn current_buffer_id(&self) -> u64 {
        self.current_tab().current_window().buffer_id
    }

    fn set_current_buffer(&mut self, buffer_id: u64) {
        let tab = self.current_tab_mut();
        let win_id = tab.current_window;
        if let Some(win) = tab.windows.get_mut(&win_id) {
            win.buffer_id = buffer_id;
        }
    }

    fn current_line(&self) -> usize {
        self.current_tab().current_window().view.cursor.line
    }

    fn split(&mut self, direction: yvim_ui::SplitDirection) {
        self.current_tab_mut().split(direction, 0.5);
    }

    fn for_each_window_buffer_id(&mut self, f: &mut dyn FnMut(&mut u64)) {
        for tab in &mut self.tabpages {
            for win in tab.windows.values_mut() {
                f(&mut win.buffer_id);
            }
        }
    }

    fn for_each_window_options(&mut self, f: &mut dyn FnMut(&mut yvim_ui::WindowOptions)) {
        for tab in &mut self.tabpages {
            for win in tab.windows.values_mut() {
                f(&mut win.options);
            }
        }
    }
}

pub struct ExContext<'a> {
    pub buffers: &'a mut Vec<yvim_buffer::Buffer>,
    pub active_buffer: &'a mut u64,
    pub ui: &'a mut dyn ExUi,
    pub vim: &'a mut yvim_vim_engine::VimState,
    pub should_quit: &'a mut bool,
    pub force_quit: &'a mut bool,
    pub message: &'a mut Option<String>,
}

impl<'a> ExContext<'a> {
    pub fn new(
        buffers: &'a mut Vec<yvim_buffer::Buffer>,
        active_buffer: &'a mut u64,
        ui: &'a mut dyn ExUi,
        vim: &'a mut yvim_vim_engine::VimState,
        should_quit: &'a mut bool,
        force_quit: &'a mut bool,
        message: &'a mut Option<String>,
    ) -> Self {
        Self {
            buffers,
            active_buffer,
            ui,
            vim,
            should_quit,
            force_quit,
            message,
        }
    }

    pub(crate) fn current_buffer_id(&self) -> u64 {
        self.ui.current_buffer_id()
    }

    pub(crate) fn current_buffer(&self) -> Option<&yvim_buffer::Buffer> {
        let id = self.current_buffer_id();
        self.buffers.iter().find(|b| b.id == id)
    }

    pub(crate) fn current_buffer_mut(&mut self) -> Option<&mut yvim_buffer::Buffer> {
        let id = self.current_buffer_id();
        self.buffers.iter_mut().find(|b| b.id == id)
    }

    pub(crate) fn next_buffer_id(&self) -> u64 {
        self.buffers.iter().map(|b| b.id).max().unwrap_or(0) + 1
    }
}
