//! Compact actions and checkboxes used during manual play.

use crate::element::{Align, Element, Justify, row, text};
use kit_base::tokens::{color, ratio, size, space, type_style};
use kit_frame::frame::Role;

const CHECKBOX: f32 = size::CHECKBOX;

/// A checkbox labelled `label`, ticked if `on`.
pub fn checkbox(label: &str, on: bool) -> Element {
    let check = check_square(CHECKBOX, on);
    Element::new(Role::Toggle)
        .name(label)
        .selected(on)
        .gap(space::M)
        .align_items(Align::Center)
        .child(check)
        .child(
            text(label)
                .style(type_style::START_LABEL)
                .color(color::TEXT_DIM),
        )
}

/// The square of a checkbox `side` points wide, with a gold border, ticked if `on`.
pub fn check_square(side: f32, on: bool) -> Element {
    row()
        .name("checkbox")
        .width(side)
        .height(side)
        .radius(size::START_CHECKBOX_RADIUS)
        .border((color::GOLD, size::BORDER))
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        // A gold inset marks the selected state without a font glyph.
        .children(on.then(|| {
            row()
                .name("tick")
                .width(side / 2.0)
                .height(side / 2.0)
                .radius(size::START_TICK_RADIUS)
                .background(color::GOLD)
        }))
}

/// `button` at the web's small size (`button-small`): shorter, with smaller type.
pub fn small(mut button: Element) -> Element {
    button.style.height = Some(size::BUTTON_HEIGHT * ratio::SMALL_SCALE);
    button.style.text.size = type_style::BUTTON.size * ratio::SMALL_SCALE;
    button.style.min_width = None;
    button
}
