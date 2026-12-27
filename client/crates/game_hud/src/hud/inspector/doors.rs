//! The whole card of an inspected Room or ordinary split card, on its side so that both halves read from left to right,
//! as MTG Arena enlarges it (`0f6xcsv1cA8` 43:00). A Room on the battlefield also shows its doors
//! as the table does (`game_table::table::doors`): a locked half is dimmed under a keyhole.

use kit_base::data::Card;
use kit_base::tokens::{color, ratio, size};
use kit_frame::frame::Role;
use kit_ui::element::{Align, Element, Justify, Position, Shown};
use kit_ui::input::{FaceId, FaceSize};
use kit_ui::widgets::icons::{KEYHOLE, KEYHOLE_SIDE};
use vellum_protocol::protocol::DoorsView;

/// `card` lying on its side.
pub(super) fn lying(card: Card) -> Card {
    Card {
        width: card.height,
        height: card.width,
        ..card
    }
}

/// The face of a split card `width` points wide, whose `card` lies on its side, with the state of its
/// `doors` if it is a Room on the battlefield.
pub(super) fn face(face: FaceId, doors: Option<&DoorsView>, width: f32, card: Card) -> Element {
    let height = width * card.height / card.width;
    let mut shown = Element::new(Role::Region)
        .name("face")
        .width(width)
        .height(height);
    shown.shows = Some(Shown::TappedFace(face, FaceSize::Full));
    let halves = doors.map(|doors| {
        [
            (&doors.left, ratio::ROOM_LEFT),
            (&doors.right, ratio::ROOM_RIGHT),
        ]
    });
    shown.children(
        halves
            .into_iter()
            .flatten()
            .filter(|(door, _)| !door.unlocked)
            .map(|(door, left)| {
                let tall = ratio::ROOM_DOWN * height;
                let side = f32::from(KEYHOLE_SIDE);
                let mut keyhole = Element::new(Role::Region)
                    .name("locked")
                    .width(side)
                    .height(side)
                    .color(color::KEYHOLE)
                    .passes(true);
                keyhole.shows = Some(Shown::Icon(KEYHOLE, KEYHOLE_SIDE));
                let above = (ratio::KEYHOLE_MIDDLE * tall - side / 2.0).max(0.0);
                let mut half = Element::new(Role::Region)
                    .name(&door.name)
                    .width(ratio::ROOM_ACROSS * width)
                    .height(tall)
                    .radius(size::TIP_RADIUS)
                    .background(color::DOOR_DIM)
                    .align_items(Align::Start)
                    .justify_content(Justify::Center)
                    .position(Position::Absolute)
                    .inset([
                        Some(ratio::ROOM_TOP * height),
                        None,
                        None,
                        Some(left * width),
                    ])
                    .passes(true)
                    .child(keyhole);
                half.style.padding = [above, 0.0, 0.0, 0.0];
                half
            }),
    )
}
