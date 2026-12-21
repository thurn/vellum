//! A text field, such as the bug report's description. While it has the focus the layer edits
//! it in place (`layout::Edit`): typing, the arrow keys with Shift to select, Home and End, a
//! double click to select a word, a drag to select, and Cmd+A, Cmd+C, Cmd+X and Cmd+V. Each
//! change is held by the layer and reported to the field’s owner.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::element::{Align, Element};
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, size, space, type_style};
use kit_frame::frame::Role;

/// What a text field holds and where its caret is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldState {
    pub text: String,
    /// The caret's byte offset in `text`.
    pub caret: u32,
    /// The selected bytes of `text`, if any.
    pub selection: Option<Range<u32>>,
    /// The words shown while `text` is empty.
    pub placeholder: String,
}

/// The state of every text field the screens show, by the field's name. The layer keeps it
/// and hands it to the screen functions (`ScreenIn::fields`), so that what a person typed
/// stays when the screen is built again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fields(BTreeMap<String, FieldState>);

impl Fields {
    /// No field's state: every field empty.
    #[must_use]
    pub const fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// The state of the field named `name`: empty until something is typed in it.
    #[must_use]
    pub fn get(&self, name: &str) -> FieldState {
        self.0.get(name).cloned().unwrap_or_default()
    }

    /// Keeps `state` as the state of the field named `name`.
    pub fn set(&mut self, name: &str, state: FieldState) {
        self.0.insert(name.to_owned(), state);
    }
}

/// Applies the shared Amethyst field chrome (field surface, 7-point corners, silver hairline
/// border, and field background) to `element`, used by both text fields and dropdown triggers.
#[must_use]
pub(crate) fn field_face(element: Element) -> Element {
    element
        .surface(MenuSurface::Field)
        .min_height(size::AMETHYST_TARGET)
        .radius(size::AMETHYST_FIELD_RADIUS)
        .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
        .background(color::AMETHYST_FIELD)
        .color(color::AMETHYST_TEXT)
        .padding(space::M)
        .gap(space::S)
        .align_items(Align::Center)
        .min_width(0.0)
        .shrink(0.0)
}

/// A text field named `name` holding `state`. It takes the focus when pressed, and shows its
/// placeholder in silver while it is empty.
#[must_use]
pub fn field(name: &str, state: &FieldState) -> Element {
    let empty = state.text.is_empty();
    let words = if empty {
        &state.placeholder
    } else {
        &state.text
    };
    let mut element =
        field_face(Element::new(Role::Field).name(name)).style(type_style::AMETHYST_VALUE);
    element.focus = true;
    if !words.is_empty() {
        element.text = Some(words.clone());
    }
    if empty {
        element.style.color = Some(color::AMETHYST_SILVER);
    }
    element.field = Some(Box::new(state.clone()));
    element
}
