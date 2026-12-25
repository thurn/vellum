//! The other face of a double-faced card, shown beside the inspected face under a heading:
//! the front face of a transformed permanent ("Transformed From"), or the back face of a card
//! whose front face can transform ("Transforms Into").

use game_art::faces::FaceList;
use game_table::words::Words;
use kit_base::data::Card;
use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Align, Element, column, text};
use kit_ui::input::FaceId;
use vellum_messages::Msg;
use vellum_protocol::protocol::{Facing, ObjectView, ZoneName};

/// The face shown beside the inspected one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct OtherFace<'a> {
    name: &'a str,
    pub(super) face: FaceId,
    /// The back face of a front face that can transform, rather than the front face of a
    /// transformed permanent.
    into: bool,
}

/// The face to show beside `object`, if it is a face-up transformed permanent or shows the
/// front face of a card that transforms. A modal double-faced card does not transform.
pub(super) fn of<'a>(object: &'a ObjectView, faces: &FaceList) -> Option<OtherFace<'a>> {
    if object.facing != Facing::Up {
        return None;
    }
    let name = object.other_face.as_deref()?;
    if object.transformed {
        let face = faces.find(name)?;
        return (object.zone == ZoneName::Battlefield).then_some(OtherFace {
            name,
            face,
            into: false,
        });
    }
    let face = faces.transforms_into(faces.find(object.printed_name()?)?)?;
    Some(OtherFace {
        name,
        face,
        into: true,
    })
}

/// The back face `face`, named `name`, to show beside its front face.
pub(super) fn back(name: &str, face: FaceId) -> OtherFace<'_> {
    OtherFace {
        name,
        face,
        into: true,
    }
}

/// The panel of `other`: its heading over its face, which is `face_width` points wide.
pub(super) fn panel(
    other: OtherFace<'_>,
    (width, pad, face_width): (f32, f32, f32),
    card: Card,
    words: &Words,
) -> Element {
    // Arena shows the original face beside a transformed permanent under "Transformed From"
    // (Jid9FrYiQSs 12:33.5, AhTcvQ-lQQQ 20:59.0), and the back face beside a front face under
    // "Transforms Into" (92KeSu_ByBg 21:30, dozRqzCdFbc 25:35).
    let (heading, message, face_name) = if other.into {
        (
            "Transforms Into",
            Msg::hud_inspector_transforms_into(),
            "back face",
        )
    } else {
        (
            "Transformed From",
            Msg::hud_inspector_transformed_from(),
            "original face",
        )
    };
    column()
        .name(&format!("{heading}: {}", other.name))
        .width(width)
        .padding(pad)
        .gap(space::S)
        .align_items(Align::Center)
        .background(color::SURFACE_SUNK)
        .radius(size::INSPECTOR_RADIUS)
        .passes(true)
        .child(
            text(&words.format(&message))
                .style(type_style::PILL)
                .color(color::TEXT)
                .max_width(width - 2.0 * pad),
        )
        .child(super::face::upright(
            other.face, face_name, face_width, card,
        ))
}
