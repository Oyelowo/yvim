/// Border drawing style for a popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BorderStyle {
    /// No border.
    None,
    /// Single-line border (┌─┐││└─┘).
    Single,
    /// Double-line border (╔═╗║║╚═╝).
    Double,
    /// Rounded border (╭─╮││╰─╯).
    Rounded,
}
