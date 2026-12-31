//! The six numbers of an inspected Attraction, with those lit up on its printing at full strength.

use kit_base::tokens::{badge, color, size, space, type_style};
use kit_frame::frame::Role;
use kit_ui::element::{Align, Element, Justify, row, text};
use vellum_protocol::protocol::AttractionView;

/// The numbers 1 to 6 in a row under the face. Printings of one Attraction differ only in these
/// lights ([CR 718.1]), and the face can show another printing's.
///
/// [CR 718.1]: https://yawgatog.com/resources/magic-rules/#R7181
pub(super) fn numbers(attraction: &AttractionView) -> Element {
    row()
        .name("lights")
        .gap(space::S)
        .justify_content(Justify::Center)
        .passes(true)
        .children((1..=6).map(|number| {
            let lit = attraction.is_lit(number);
            let (ink, fill, edge) = if lit {
                (color::GOLD, badge::COUNTER, color::METAL_BRIGHT)
            } else {
                (color::TEXT_DIM, color::SURFACE_SUNK, color::SURFACE_SUNK)
            };
            let side = type_style::ENTRY.size * type_style::ENTRY.line_height + space::S;
            Element::new(Role::Region)
                .name(if lit { LIT } else { UNLIT }[usize::from(number) - 1])
                .width(side)
                .height(side)
                .radius(size::TIP_RADIUS)
                .background(fill)
                .border((edge, size::MENU_BORDER))
                .align_items(Align::Center)
                .justify_content(Justify::Center)
                .passes(true)
                .child(
                    text(&number.to_string())
                        .style(type_style::ENTRY)
                        .color(ink)
                        .passes(true),
                )
        }))
}

/// What the tree calls each number.
const LIT: [&str; 6] = ["1 lit", "2 lit", "3 lit", "4 lit", "5 lit", "6 lit"];
const UNLIT: [&str; 6] = [
    "1 unlit", "2 unlit", "3 unlit", "4 unlit", "5 unlit", "6 unlit",
];
