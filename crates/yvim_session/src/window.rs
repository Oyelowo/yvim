//! Serializable window, tabpage, and layout state types.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::buffer::CursorState;

/// A tabpage with its windows and layout.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TabpageState {
    /// Tabpage ID.
    pub id: u64,
    /// Currently focused window ID.
    pub current_window: u64,
    /// Width in cells.
    pub width: usize,
    /// Height in cells.
    pub height: usize,
    /// All windows in this tabpage.
    pub windows: Vec<WindowState>,
    /// Layout tree.
    pub layout: LayoutNodeState,
}

/// A window's saved state.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct WindowState {
    /// Window ID.
    pub id: u64,
    /// ID of the displayed buffer.
    pub buffer_id: u64,
    /// X position in the grid.
    pub x: usize,
    /// Y position in the grid.
    pub y: usize,
    /// Width in cells.
    pub width: usize,
    /// Height in cells.
    pub height: usize,
    /// Cursor position.
    pub cursor: CursorState,
    /// View top line.
    pub top_line: usize,
    /// View left column.
    pub left_col: usize,
    /// Window options.
    pub options: WindowOptionsState,
    /// Whether this is a floating window.
    pub is_float: bool,
}

impl From<&yvim_ui::Window> for WindowState {
    fn from(win: &yvim_ui::Window) -> Self {
        Self {
            id: win.id.0,
            buffer_id: win.buffer_id,
            x: win.x,
            y: win.y,
            width: win.width,
            height: win.height,
            cursor: CursorState {
                line: win.view.cursor.line,
                col: win.view.cursor.col,
                col_display: win.view.cursor.col_display,
            },
            top_line: win.view.top_line,
            left_col: win.view.left_col,
            options: WindowOptionsState {
                wrap: win.options.wrap,
                linebreak: win.options.linebreak,
                number: win.options.number,
                relativenumber: win.options.relativenumber,
                cursorline: win.options.cursorline,
                cursorcolumn: win.options.cursorcolumn,
                list: win.options.list,
                spell: win.options.spell,
                foldenable: win.options.foldenable,
            },
            is_float: win.float_config.is_some(),
        }
    }
}

impl WindowState {
    /// Apply this saved state to an existing window.
    pub fn apply_to(&self, win: &mut yvim_ui::Window) {
        win.buffer_id = self.buffer_id;
        win.x = self.x;
        win.y = self.y;
        win.width = self.width;
        win.height = self.height;
        win.view.cursor = yvim_ui::CursorPosition {
            line: self.cursor.line,
            col: self.cursor.col,
            col_display: self.cursor.col_display,
        };
        win.view.top_line = self.top_line;
        win.view.left_col = self.left_col;
        win.options = self.options.clone().into();
    }
}

impl From<WindowOptionsState> for yvim_ui::WindowOptions {
    fn from(opts: WindowOptionsState) -> Self {
        Self {
            wrap: opts.wrap,
            linebreak: opts.linebreak,
            number: opts.number,
            relativenumber: opts.relativenumber,
            cursorline: opts.cursorline,
            cursorcolumn: opts.cursorcolumn,
            list: opts.list,
            spell: opts.spell,
            foldenable: opts.foldenable,
        }
    }
}

/// Serializable window options.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Default)]
pub struct WindowOptionsState {
    /// `wrap`
    pub wrap: bool,
    /// `linebreak`
    pub linebreak: bool,
    /// `number`
    pub number: bool,
    /// `relativenumber`
    pub relativenumber: bool,
    /// `cursorline`
    pub cursorline: bool,
    /// `cursorcolumn`
    pub cursorcolumn: bool,
    /// `list`
    pub list: bool,
    /// `spell`
    pub spell: bool,
    /// `foldenable`
    pub foldenable: bool,
}

/// Serializable layout tree node.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum LayoutNodeState {
    /// A leaf containing a window ID.
    Leaf(u64),
    /// A split node.
    Split {
        /// Direction: `"horizontal"` or `"vertical"`.
        direction: String,
        /// Split ratio (0.0–1.0).
        ratio: f64,
        /// Left/top child.
        left: Box<LayoutNodeState>,
        /// Right/bottom child.
        right: Box<LayoutNodeState>,
    },
}

impl From<&yvim_ui::LayoutNode> for LayoutNodeState {
    fn from(node: &yvim_ui::LayoutNode) -> Self {
        match node {
            yvim_ui::LayoutNode::Leaf(id) => LayoutNodeState::Leaf(id.0),
            yvim_ui::LayoutNode::Split {
                direction,
                ratio,
                left,
                right,
            } => LayoutNodeState::Split {
                direction: match direction {
                    yvim_ui::SplitDirection::Horizontal => "horizontal".into(),
                    yvim_ui::SplitDirection::Vertical => "vertical".into(),
                },
                ratio: *ratio,
                left: Box::new((&**left).into()),
                right: Box::new((&**right).into()),
            },
        }
    }
}

impl From<LayoutNodeState> for yvim_ui::LayoutNode {
    fn from(node: LayoutNodeState) -> Self {
        match node {
            LayoutNodeState::Leaf(id) => Self::Leaf(yvim_ui::WindowId(id)),
            LayoutNodeState::Split {
                direction,
                ratio,
                left,
                right,
            } => Self::Split {
                direction: match direction.as_str() {
                    "vertical" => yvim_ui::SplitDirection::Vertical,
                    _ => yvim_ui::SplitDirection::Horizontal,
                },
                ratio,
                left: Box::new((*left).into()),
                right: Box::new((*right).into()),
            },
        }
    }
}

impl From<&yvim_ui::Tabpage> for TabpageState {
    fn from(tab: &yvim_ui::Tabpage) -> Self {
        Self {
            id: tab.id.0,
            current_window: tab.current_window.0,
            width: tab.width,
            height: tab.height,
            windows: tab.windows.values().map(WindowState::from).collect(),
            layout: (&tab.root).into(),
        }
    }
}

impl TabpageState {
    /// Build a [`yvim_ui::Tabpage`] from this saved state.
    pub fn create_tabpage(&self) -> yvim_ui::Tabpage {
        let mut tab = yvim_ui::Tabpage {
            id: yvim_ui::TabpageId(self.id),
            root: self.layout.clone().into(),
            windows: HashMap::new(),
            current_window: yvim_ui::WindowId(self.current_window),
            width: self.width,
            height: self.height,
        };
        for win_state in &self.windows {
            let mut win = yvim_ui::Window::new(
                yvim_ui::WindowId(win_state.id),
                win_state.buffer_id,
                win_state.x,
                win_state.y,
                win_state.width,
                win_state.height,
            );
            win_state.apply_to(&mut win);
            tab.windows.insert(yvim_ui::WindowId(win_state.id), win);
        }
        tab
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layout_node_conversion() {
        let node = yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(42));
        let state: LayoutNodeState = (&node).into();
        assert!(matches!(state, LayoutNodeState::Leaf(42)));
    }

    #[test]
    fn test_layout_node_roundtrip() {
        let node = yvim_ui::LayoutNode::Split {
            direction: yvim_ui::SplitDirection::Horizontal,
            ratio: 0.5,
            left: Box::new(yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(1))),
            right: Box::new(yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(2))),
        };
        let state: LayoutNodeState = (&node).into();
        let restored: yvim_ui::LayoutNode = state.into();
        match restored {
            yvim_ui::LayoutNode::Split {
                direction,
                ratio,
                left,
                right,
            } => {
                assert_eq!(direction, yvim_ui::SplitDirection::Horizontal);
                assert!((ratio - 0.5).abs() < f64::EPSILON);
                assert!(matches!(
                    *left,
                    yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(1))
                ));
                assert!(matches!(
                    *right,
                    yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(2))
                ));
            }
            _ => panic!("expected split node"),
        }
    }

    #[test]
    fn test_window_state_roundtrip() {
        let mut win = yvim_ui::Window::new(yvim_ui::WindowId(3), 1, 0, 0, 80, 24);
        win.move_cursor_to(5, 10);
        win.view.top_line = 2;
        win.options.wrap = true;

        let state: WindowState = (&win).into();
        let mut restored = yvim_ui::Window::new(yvim_ui::WindowId(3), 0, 0, 0, 0, 0);
        state.apply_to(&mut restored);

        assert_eq!(restored.buffer_id, win.buffer_id);
        assert_eq!(restored.view.cursor, win.view.cursor);
        assert_eq!(restored.view.top_line, win.view.top_line);
        assert_eq!(restored.options.wrap, win.options.wrap);
    }

    #[test]
    fn test_tabpage_create() {
        let mut tab = yvim_ui::Tabpage::new(yvim_ui::TabpageId(1), 80, 24);
        tab.split(yvim_ui::SplitDirection::Horizontal, 0.5);

        let state: TabpageState = (&tab).into();
        let restored = state.create_tabpage();

        assert_eq!(restored.id.0, tab.id.0);
        assert_eq!(restored.windows.len(), tab.windows.len());
        assert_eq!(restored.current_window.0, tab.current_window.0);
    }

    #[test]
    fn test_layout_unknown_direction_defaults_to_horizontal() {
        let state = LayoutNodeState::Split {
            direction: "diagonal".to_string(),
            ratio: 0.3,
            left: Box::new(LayoutNodeState::Leaf(1)),
            right: Box::new(LayoutNodeState::Leaf(2)),
        };
        let node: yvim_ui::LayoutNode = state.into();
        match node {
            yvim_ui::LayoutNode::Split { direction, .. } => {
                assert_eq!(direction, yvim_ui::SplitDirection::Horizontal);
            }
            _ => panic!("expected split"),
        }
    }

    #[test]
    fn test_layout_node_deep_roundtrip() {
        let node = yvim_ui::LayoutNode::Split {
            direction: yvim_ui::SplitDirection::Vertical,
            ratio: 0.25,
            left: Box::new(yvim_ui::LayoutNode::Split {
                direction: yvim_ui::SplitDirection::Horizontal,
                ratio: 0.5,
                left: Box::new(yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(1))),
                right: Box::new(yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(2))),
            }),
            right: Box::new(yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(3))),
        };

        let state: LayoutNodeState = (&node).into();
        let restored: yvim_ui::LayoutNode = state.into();
        match restored {
            yvim_ui::LayoutNode::Split {
                direction,
                ratio,
                left,
                right,
            } => {
                assert_eq!(direction, yvim_ui::SplitDirection::Vertical);
                assert!((ratio - 0.25).abs() < f64::EPSILON);
                match *left {
                    yvim_ui::LayoutNode::Split {
                        direction: d,
                        ratio: r,
                        left: l,
                        right: rgt,
                    } => {
                        assert_eq!(d, yvim_ui::SplitDirection::Horizontal);
                        assert!((r - 0.5).abs() < f64::EPSILON);
                        assert!(matches!(
                            *l,
                            yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(1))
                        ));
                        assert!(matches!(
                            *rgt,
                            yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(2))
                        ));
                    }
                    _ => panic!("expected nested split"),
                }
                assert!(matches!(
                    *right,
                    yvim_ui::LayoutNode::Leaf(yvim_ui::WindowId(3))
                ));
            }
            _ => panic!("expected split"),
        }
    }

    #[test]
    fn test_tabpage_empty_windows() {
        let state = TabpageState {
            id: 7,
            current_window: 1,
            width: 80,
            height: 24,
            windows: Vec::new(),
            layout: LayoutNodeState::Leaf(1),
        };
        let restored = state.create_tabpage();
        assert_eq!(restored.id.0, 7);
        assert!(restored.windows.is_empty());
    }

    #[test]
    fn test_window_options_default_all_false() {
        let opts = WindowOptionsState::default();
        let ui_opts: yvim_ui::WindowOptions = opts.into();
        assert!(!ui_opts.wrap);
        assert!(!ui_opts.number);
        assert!(!ui_opts.cursorline);
        assert!(!ui_opts.foldenable);
    }

    #[test]
    fn test_window_state_serde_roundtrip() {
        fn prop(state: WindowState) -> bool {
            let json = serde_json::to_string(&state).unwrap();
            let restored: WindowState = serde_json::from_str(&json).unwrap();
            state == restored
        }
        quickcheck::quickcheck(prop as fn(WindowState) -> bool);
    }

    #[test]
    fn test_layout_node_state_serde_roundtrip() {
        fn prop(state: LayoutNodeState) -> bool {
            let json = serde_json::to_string(&state).unwrap();
            let restored: LayoutNodeState = serde_json::from_str(&json).unwrap();
            state == restored
        }
        quickcheck::quickcheck(prop as fn(LayoutNodeState) -> bool);
    }

    #[test]
    fn test_tabpage_state_serde_roundtrip() {
        fn prop(state: TabpageState) -> bool {
            let json = serde_json::to_string(&state).unwrap();
            let restored: TabpageState = serde_json::from_str(&json).unwrap();
            state == restored
        }
        quickcheck::quickcheck(prop as fn(TabpageState) -> bool);
    }
}
