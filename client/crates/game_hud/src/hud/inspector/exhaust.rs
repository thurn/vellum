//! The badge of a permanent's unused exhaust abilities on its inspected card.

use kit_base::data::profiles::Inspector;
use kit_base::tokens::{badge, color, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Align, Element, Justify, Position, Shown, text};
use kit_ui::widgets::icons::{EXHAUST, LOCK_SIDE};
use vellum_protocol::protocol::ObjectView;

/// The badge at the upper left of a card `width` points wide, under its name, for as long as
/// `object` has an exhaust ability left to activate. MTG Arena's enlarged card has one there
/// (`4KQXE9AfCUs` 28:50). With two or more abilities left, their number is beside the battery,
/// as on the table (`game_table::table::badges`), and it begins where `data` puts it.
pub(super) fn badge(object: &ObjectView, width: f32, data: Inspector) -> Option<Element> {
    let left = object.exhausts_left()?;
    let icon = f32::from(LOCK_SIDE);
    let mut battery = Element::new(Role::Region)
        .width(icon)
        .height(icon)
        .color(color::GOLD)
        .passes(true);
    battery.shows = Some(Shown::Icon(EXHAUST, LOCK_SIDE));
    let [from_left, from_top] = data.mark;
    let tile = Element::new(Role::Region)
        .name("exhaust")
        .padding(space::S)
        .gap(space::S)
        .radius(size::TIP_RADIUS)
        .background(badge::COUNTER)
        .border((color::METAL_BRIGHT, size::MENU_BORDER))
        .align_items(Align::Center)
        .justify_content(Justify::Center)
        .position(Position::Absolute)
        .inset([Some(from_top * width), None, None, Some(from_left * width)])
        .passes(true)
        .child(battery);
    Some(tile.children((left > 1).then(|| {
        text(&left.to_string())
            .style(type_style::ENTRY)
            .color(color::GOLD)
            .passes(true)
    })))
}
