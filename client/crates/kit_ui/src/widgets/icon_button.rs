//! A button that shows an icon instead of words, such as the settings gear: a round face of
//! dark glass 44 points across with a faint blue-grey rim, its 22-point glyph in the dim text
//! color. Under the pointer the rim turns lavender and the glyph brightens, and held down the
//! face darkens (the flat layer's `write` draws those states). It is a table surface
//! (`Element::table_surface`), which the Enhanced tier lights as a face over the table.

use super::{IconId, icons};
use crate::element::{Border, Element, Shown};
use kit_base::paint::MenuSurface;
use kit_base::tokens::{color, shadow, size};
use kit_frame::frame::Role;

/// A button showing the icon `icon`, named `name` because it has no words.
#[must_use]
pub fn icon_button(icon: IconId, name: &str) -> Element {
    round(Role::Button, icon, name).table_surface(MenuSurface::Button)
}

/// A round icon control of `role`: the face, rim and glyph every icon button has.
pub(super) fn round(role: Role, icon: IconId, name: &str) -> Element {
    let mut element = Element::new(role)
        .name(name)
        .width(size::ICON_BUTTON)
        .height(size::ICON_BUTTON)
        .shrink(0.0)
        .background(color::ICON_BUTTON)
        .radius(size::ICON_BUTTON / 2.0);
    // The rim is an inset ring of the box shadow, not a border, so the button's usual border
    // is turned off.
    element.style.border = Some(Border::uniform([0; 4], 0.0));
    element.style.box_shadow = shadow::ICON_BUTTON.to_vec();
    // At the one size the atlas holds the icon: 22 points for most, as `size::ICON` is, and 28
    // for full control's mark, whose artwork is drawn larger.
    element.shows = Some(Shown::Icon(icon, icons::atlas_size(icon)));
    element
}
