//! A button that shows an icon instead of words, such as the settings gear or a menu header's
//! close mark. Icon buttons share a 44-point touch target (or 40-point for inline bare
//! annotations) and vary along [`IconButtonStyle`]:
//! - [`IconButtonStyle::Table`]: a round dark-glass disc with a faint blue-grey rim over the game
//!   table (`Element::table_surface`), its glyph in the dim text color.
//! - [`IconButtonStyle::Card`]: a round disc on a lit menu card surface (`MenuSurface::Button`),
//!   with the card field fill, drop shadow, and heading glyph color.
//! - [`IconButtonStyle::Header`]: a transparent 44-point target holding a smaller silver-rimmed
//!   disc, for menu card headers.
//! - [`IconButtonStyle::Bare`]: a transparent 40-point target holding a bare glyph with no disc or
//!   rim, for inline help annotations.

use super::{IconId, icons};
use crate::element::{Align, Border, Element, Justify, Shown, row};
use kit_base::paint::{MenuSurface, Shadow};
use kit_base::tokens::{color, shadow, size, space};
use kit_frame::frame::Role;

/// The visual chrome and surface of an icon button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconButtonStyle {
    /// A 44-point dark-glass disc with a faint blue-grey rim over the game table.
    Table,
    /// A 44-point disc styled for a lit menu card surface.
    Card,
    /// A 44-point transparent target holding a smaller silver-rimmed disc, for menu headers.
    Header,
    /// A 40-point transparent target holding a bare glyph with no disc or rim, for inline
    /// annotations.
    Bare,
}

/// A button showing the icon `icon`, named `name` because it has no words, styled as a table disc.
#[must_use]
pub fn icon_button(icon: IconId, name: &str) -> Element {
    icon_button_styled(icon, name, IconButtonStyle::Table)
}

/// A button showing the icon `icon`, named `name`, with explicit [`IconButtonStyle`] chrome.
#[must_use]
pub fn icon_button_styled(icon: IconId, name: &str, style: IconButtonStyle) -> Element {
    match style {
        IconButtonStyle::Table => disc(icon, name, color::ICON_BUTTON, &shadow::ICON_BUTTON)
            .table_surface(MenuSurface::Button),
        IconButtonStyle::Card => disc(icon, name, color::AMETHYST_FIELD, &shadow::AMETHYST_FACE)
            .surface(MenuSurface::Button)
            .color(color::AMETHYST_HEADING),
        IconButtonStyle::Header => Element::new(Role::Button)
            .name(name)
            .width(size::ICON_BUTTON)
            .height(size::ICON_BUTTON)
            .shrink(0.0)
            .background([0; 4])
            .border(([0; 4], 0.0))
            .align_items(Align::Center)
            .justify_content(Justify::Center)
            .child(rimmed_mark(icon)),
        IconButtonStyle::Bare => {
            let mut element = Element::new(Role::Button)
                .name(name)
                .width(size::AMETHYST_TARGET)
                .height(size::AMETHYST_TARGET)
                .shrink(0.0)
                .background([0; 4])
                .border(([0; 4], 0.0));
            element.shows = Some(Shown::Icon(icon, icons::BUTTON_SIDE));
            element
        }
    }
}

/// The silver-rimmed circular badge around `icon`, drawn inside a menu header button or notice.
#[must_use]
pub(super) fn rimmed_mark(icon: IconId) -> Element {
    let side = size::ICON_BUTTON - space::M;
    let mut mark = row()
        .width(side)
        .height(side)
        .radius(side / 2.0)
        .border((color::AMETHYST_SILVER, size::AMETHYST_HAIRLINE))
        .background(color::AMETHYST_PANEL)
        .color(color::AMETHYST_TEXT)
        .box_shadow(shadow::AMETHYST_INSET.to_vec())
        .parent_highlight_shadow(&shadow::AMETHYST_POINTED)
        .passes(true);
    mark.shows = Some(Shown::Icon(icon, icons::BUTTON_SIDE));
    mark.shrink(0.0)
}

/// A 44-point round disc button: the shared geometry, rimless border, and atlas-sized glyph for
/// table and card disc variants.
fn disc(icon: IconId, name: &str, background: [u8; 4], box_shadow: &[Shadow]) -> Element {
    let mut element = Element::new(Role::Button)
        .name(name)
        .width(size::ICON_BUTTON)
        .height(size::ICON_BUTTON)
        .shrink(0.0)
        .background(background)
        .radius(size::ICON_BUTTON / 2.0);
    // The rim is an inset ring of the box shadow, not a border, so the button's usual border
    // is turned off.
    element.style.border = Some(Border::uniform([0; 4], 0.0));
    element.style.box_shadow = box_shadow.to_vec();
    // At the one size the atlas holds the icon: 22 points for most, as `size::ICON` is, and 28
    // for full control's mark, whose artwork is drawn larger.
    element.shows = Some(Shown::Icon(icon, icons::atlas_size(icon)));
    element
}
