//! Tabpage management.

use std::collections::HashMap;

use crate::layout::{LayoutNode, SplitDirection};
use crate::window::{FloatConfig, Window, WindowId};

/// Unique tabpage ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TabpageId(pub u64);

/// Minimum width/height required by a layout subtree so that every leaf can be
/// at least one cell large.
fn min_size(node: &LayoutNode) -> (usize, usize) {
    match node {
        LayoutNode::Leaf(_) => (1, 1),
        LayoutNode::Split {
            direction,
            left,
            right,
            ..
        } => {
            let (lw, lh) = min_size(left);
            let (rw, rh) = min_size(right);
            match direction {
                SplitDirection::Horizontal => (lw + rw, lh.max(rh)),
                SplitDirection::Vertical => (lw.max(rw), lh + rh),
            }
        }
    }
}

/// Tabpage containing a layout tree.
pub struct Tabpage {
    pub id: TabpageId,
    pub root: LayoutNode,
    pub windows: HashMap<WindowId, Window>,
    pub current_window: WindowId,
    pub width: usize,
    pub height: usize,
}

impl Tabpage {
    pub fn new(id: TabpageId, width: usize, height: usize) -> Self {
        let win_id = WindowId(1);
        let mut windows = HashMap::new();
        windows.insert(win_id, Window::new(win_id, 1, 0, 0, width, height));
        Self {
            id,
            root: LayoutNode::Leaf(win_id),
            windows,
            current_window: win_id,
            width,
            height,
        }
    }

    pub fn get_window(&self, id: WindowId) -> Option<&Window> {
        self.windows.get(&id)
    }

    pub fn get_window_mut(&mut self, id: WindowId) -> Option<&mut Window> {
        self.windows.get_mut(&id)
    }

    pub fn current_window(&self) -> &Window {
        self.windows
            .get(&self.current_window)
            .or_else(|| self.windows.values().next())
            .expect("TabPage has no windows — this is a bug in window management")
    }

    pub fn current_window_mut(&mut self) -> &mut Window {
        if !self.windows.contains_key(&self.current_window)
            && let Some(&first_id) = self.windows.keys().next()
        {
            self.current_window = first_id;
        }
        self.windows
            .get_mut(&self.current_window)
            .expect("TabPage has no windows — this is a bug in window management")
    }

    /// Returns a reference to the current window, or `None` if there are no windows.
    pub fn try_current_window(&self) -> Option<&Window> {
        self.windows
            .get(&self.current_window)
            .or_else(|| self.windows.values().next())
    }

    /// Returns a mutable reference to the current window, or `None` if there are no windows.
    pub fn try_current_window_mut(&mut self) -> Option<&mut Window> {
        if !self.windows.contains_key(&self.current_window)
            && let Some(&first_id) = self.windows.keys().next()
        {
            self.current_window = first_id;
        }
        self.windows.get_mut(&self.current_window)
    }

    pub fn split(&mut self, direction: SplitDirection, ratio: f64) {
        let old_id = self.current_window;
        let old_win = match self.windows.get(&old_id) {
            Some(w) => w,
            None => return,
        };

        let ratio = Self::validated_ratio(ratio);
        let new_id = WindowId(self.windows.keys().map(|k| k.0).max().unwrap_or(0) + 1);
        let (new_pos, old_pos) = match direction {
            SplitDirection::Horizontal => {
                if old_win.width < 2 {
                    return;
                }
                let new_w = ((old_win.width as f64 * ratio) as usize).clamp(1, old_win.width - 1);
                let old_w = old_win.width - new_w;
                (
                    (old_win.x + old_w, old_win.y, new_w, old_win.height),
                    (old_win.x, old_win.y, old_w, old_win.height),
                )
            }
            SplitDirection::Vertical => {
                if old_win.height < 2 {
                    return;
                }
                let new_h = ((old_win.height as f64 * ratio) as usize).clamp(1, old_win.height - 1);
                let old_h = old_win.height - new_h;
                (
                    (old_win.x, old_win.y + old_h, old_win.width, new_h),
                    (old_win.x, old_win.y, old_win.width, old_h),
                )
            }
        };

        let new_win = Window::new(
            new_id,
            old_win.buffer_id,
            new_pos.0,
            new_pos.1,
            new_pos.2,
            new_pos.3,
        );
        self.windows.insert(new_id, new_win);

        if let Some(win) = self.windows.get_mut(&old_id) {
            win.x = old_pos.0;
            win.y = old_pos.1;
            win.width = old_pos.2;
            win.height = old_pos.3;
        }

        // Update layout tree
        self.replace_leaf(
            old_id,
            LayoutNode::Split {
                direction,
                ratio,
                left: Box::new(LayoutNode::Leaf(old_id)),
                right: Box::new(LayoutNode::Leaf(new_id)),
            },
        );

        self.current_window = new_id;
    }

    fn replace_leaf(&mut self, target: WindowId, replacement: LayoutNode) {
        self.root = Self::replace_in_node(&self.root, target, replacement);
    }

    fn replace_in_node(node: &LayoutNode, target: WindowId, replacement: LayoutNode) -> LayoutNode {
        match node {
            LayoutNode::Leaf(id) if *id == target => replacement,
            LayoutNode::Leaf(id) => LayoutNode::Leaf(*id),
            LayoutNode::Split {
                direction,
                ratio,
                left,
                right,
            } => LayoutNode::Split {
                direction: *direction,
                ratio: *ratio,
                left: Box::new(Self::replace_in_node(left, target, replacement.clone())),
                right: Box::new(Self::replace_in_node(right, target, replacement)),
            },
        }
    }

    pub fn close_window(&mut self, id: WindowId) {
        if self.windows.len() <= 1 || !self.windows.contains_key(&id) {
            return;
        }
        self.windows.remove(&id);
        self.root = Self::remove_from_node(&self.root, id);
        if self.current_window == id {
            self.current_window = self.windows.keys().next().copied().unwrap_or(id);
        }
        // Re-apply the layout so remaining windows fill the tabpage again.
        self.resize(self.width, self.height);
    }

    fn remove_from_node(node: &LayoutNode, target: WindowId) -> LayoutNode {
        match node {
            LayoutNode::Leaf(id) if *id == target => LayoutNode::Leaf(WindowId(0)), // placeholder
            LayoutNode::Leaf(id) => LayoutNode::Leaf(*id),
            LayoutNode::Split {
                direction,
                ratio,
                left,
                right,
            } => {
                let new_left = Self::remove_from_node(left, target);
                let new_right = Self::remove_from_node(right, target);
                match (&new_left, &new_right) {
                    (LayoutNode::Leaf(WindowId(0)), other) => (*other).clone(),
                    (other, LayoutNode::Leaf(WindowId(0))) => (*other).clone(),
                    _ => LayoutNode::Split {
                        direction: *direction,
                        ratio: *ratio,
                        left: Box::new(new_left),
                        right: Box::new(new_right),
                    },
                }
            }
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.apply_layout(&self.root.clone(), 0, 0, width, height);
        if let Some(win) = self.try_current_window_mut() {
            win.ensure_cursor_visible();
        }
    }

    fn apply_layout(&mut self, node: &LayoutNode, x: usize, y: usize, w: usize, h: usize) {
        match node {
            LayoutNode::Leaf(id) => {
                if let Some(win) = self.windows.get_mut(id) {
                    win.x = x;
                    win.y = y;
                    win.width = w;
                    win.height = h;
                }
            }
            LayoutNode::Split {
                direction,
                ratio,
                left,
                right,
            } => {
                let ratio = Self::validated_ratio(*ratio);
                match direction {
                    SplitDirection::Horizontal => {
                        let (left_min_w, _) = min_size(left);
                        let (right_min_w, _) = min_size(right);
                        let max_left_w = w.saturating_sub(right_min_w);
                        let raw_left_w = (w as f64 * ratio) as usize;
                        let left_w = if max_left_w >= left_min_w {
                            raw_left_w.clamp(left_min_w, max_left_w)
                        } else {
                            // Not enough space for both subtrees; divide by minimums.
                            let total_min = left_min_w + right_min_w;
                            left_min_w
                                .checked_mul(w)
                                .and_then(|num| num.checked_div(total_min))
                                .unwrap_or(0)
                        };
                        self.apply_layout(left, x, y, left_w, h);
                        self.apply_layout(right, x + left_w, y, w - left_w, h);
                    }
                    SplitDirection::Vertical => {
                        let (_, left_min_h) = min_size(left);
                        let (_, right_min_h) = min_size(right);
                        let max_left_h = h.saturating_sub(right_min_h);
                        let raw_left_h = (h as f64 * ratio) as usize;
                        let left_h = if max_left_h >= left_min_h {
                            raw_left_h.clamp(left_min_h, max_left_h)
                        } else {
                            let total_min = left_min_h + right_min_h;
                            left_min_h
                                .checked_mul(h)
                                .and_then(|num| num.checked_div(total_min))
                                .unwrap_or(0)
                        };
                        self.apply_layout(left, x, y, w, left_h);
                        self.apply_layout(right, x, y + left_h, w, h - left_h);
                    }
                }
            }
        }
    }

    fn validated_ratio(ratio: f64) -> f64 {
        ratio.clamp(0.05, 0.95)
    }

    pub fn add_float(&mut self, config: FloatConfig, buffer_id: u64) -> WindowId {
        let id = WindowId(self.windows.keys().map(|k| k.0).max().unwrap_or(0) + 1);
        let mut win = Window::new(
            id,
            buffer_id,
            config.col,
            config.row,
            config.width,
            config.height,
        );
        win.float_config = Some(config);
        self.windows.insert(id, win);
        id
    }
}
