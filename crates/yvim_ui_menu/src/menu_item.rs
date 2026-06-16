use crate::Menu;

/// Identifier for a menu action.
pub type ActionId = String;

/// A single entry in a menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuItem {
    /// Display label.
    pub label: String,
    /// Keyboard shortcut string.
    pub shortcut: String,
    /// What happens when this item is selected.
    pub action: ItemAction,
}

/// Possible actions for a menu item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemAction {
    /// Emit an action ID.
    Action(ActionId),
    /// Open a nested submenu.
    Submenu(Box<Menu>),
}
