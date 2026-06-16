//! Picker item and match highlight types.

/// A single item in the picker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickerItem {
    pub id: usize,
    pub text: String,
    pub display: String,
    pub preview: Option<String>,
    pub icon: Option<char>,
    pub kind: Option<String>,
}

/// Match highlight positions.
#[derive(Clone, Debug, PartialEq)]
pub struct MatchHighlight {
    pub positions: Vec<usize>,
    pub score: f64,
}
