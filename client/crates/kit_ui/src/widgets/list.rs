//! A list of rows, such as the game log, the card gallery's entries, or a menu's option rows.
//! [`list`] builds a scrollable, keyboard-focusable column where up and down keys highlight the
//! next or previous row and Return presses the highlighted one (`Layer::navigate`). [`list_with`]
//! lets callers pick the overflow and focus behavior explicitly via [`ListOptions`].

use crate::element::{Element, Overflow, column};
use kit_frame::frame::Role;

/// Scroll and keyboard-focus behavior of a [`Role::List`] container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListOptions {
    /// Whether the list clips and scrolls its rows when they pass its box.
    pub overflow: Overflow,
    /// Whether the list container itself takes keyboard focus so arrow keys navigate its rows.
    pub focus: bool,
}

impl ListOptions {
    /// A scrollable, focusable list (the default for [`list`]).
    pub const SCROLLABLE: Self = Self {
        overflow: Overflow::Scroll,
        focus: true,
    };

    /// A non-scrolling, non-focusable list whose rows handle their own focus (used for inline
    /// menu option lists).
    pub const INLINE: Self = Self {
        overflow: Overflow::Visible,
        focus: false,
    };
}

/// A scrollable, focusable list named `name` showing `rows` top to bottom. Each row that has a
/// press, or takes the focus, is one the keys move through.
#[must_use]
pub fn list(name: &str, rows: impl IntoIterator<Item = Element>) -> Element {
    list_with(name, rows, ListOptions::SCROLLABLE)
}

/// A list named `name` showing `rows` top to bottom with explicit scroll and focus `options`.
#[must_use]
pub fn list_with(
    name: &str,
    rows: impl IntoIterator<Item = Element>,
    options: ListOptions,
) -> Element {
    let mut element = column()
        .name(name)
        .overflow(options.overflow)
        .children(rows);
    element.role = Role::List;
    element.focus = options.focus;
    element
}
