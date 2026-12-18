//! The rows of a menu, which `amethyst::options` draws as a dropdown's choices.

use crate::element::Action;

/// One row of a menu.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuRow {
    pub label: String,
    /// The words of the key that does the same, shown at the row's end, as
    /// `element::describe` writes a binding for the host's platform.
    pub key: Option<String>,
    /// Whether the row shows a check mark.
    pub checked: bool,
    /// Whether a press on the row does anything now.
    pub enabled: bool,
    /// The owning feature’s message for choosing this item.
    pub action: Option<Action>,
    /// The rows of the submenu it opens, if any. A row with a submenu sends no press of its
    /// own: it opens the submenu.
    pub submenu: Vec<MenuRow>,
}

impl MenuRow {
    /// An enabled row showing `label`, with no key, check mark or submenu.
    #[must_use]
    pub fn new(label: &str) -> Self {
        Self {
            label: label.to_owned(),
            key: None,
            checked: false,
            enabled: true,
            action: None,
            submenu: Vec::new(),
        }
    }
}
