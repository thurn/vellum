//! The badges with an icon on the inspected card: unused exhaust abilities and the party it
//! counts.

use kit_base::data::profiles::Inspector;
use kit_base::tokens::{badge, color, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Align, Element, Justify, Position, Shown, text};
use kit_ui::widgets::icons::{EXHAUST, IconId, LOCK_SIDE, PARTY};
use vellum_protocol::protocol::ObjectView;

/// The badge of `object`'s unused exhaust abilities, for as long as it has one left to activate.
/// MTG Arena's enlarged card has one there (`4KQXE9AfCUs` 28:50). With two or more abilities
/// left, their number is beside the battery, as on the table (`game_table::table::badges`).
pub(super) fn exhaust(object: &ObjectView, width: f32, data: Inspector) -> Option<Element> {
    let left = object.exhausts_left()?;
    Some(tile(
        "exhaust",
        (EXHAUST, (left > 1).then_some(left)),
        width,
        data,
    ))
}

/// The badge of the party that `object` counts, as on the table.
pub(super) fn party(object: &ObjectView, width: f32, data: Inspector) -> Option<Element> {
    let party = object.party.as_ref()?;
    Some(tile("party", (PARTY, Some(party.size)), width, data))
}

/// A badge named `name` at the upper left of a card `width` points wide, under its name, where
/// `data` puts it: `icon`, and `number` beside it.
fn tile(name: &str, (icon, number): (IconId, Option<u8>), width: f32, data: Inspector) -> Element {
    let side = f32::from(LOCK_SIDE);
    let mut picture = Element::new(Role::Region)
        .width(side)
        .height(side)
        .color(color::GOLD)
        .passes(true);
    picture.shows = Some(Shown::Icon(icon, LOCK_SIDE));
    let [from_left, from_top] = data.mark;
    Element::new(Role::Region)
        .name(name)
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
        .child(picture)
        .children(number.map(|number| {
            text(&number.to_string())
                .style(type_style::ENTRY)
                .color(color::GOLD)
                .passes(true)
        }))
}
