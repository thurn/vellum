//! The picture of the inspected card at the top of its panel.

use game_art::badges::evidence_text;
use kit_base::data::Card;
use kit_frame::frame::Role;
use kit_ui::element::{Element, Shown};
use kit_ui::input::{FaceId, FaceSize};
use kit_ui::widgets::card_chooser::corner_badge;

use super::view::CardInputs;
use super::{doors, exhaust};

/// The inspected card's face `inner` points wide, on its side for a Room, with the badges it has.
pub(super) fn card(input: &CardInputs<'_>, inner: f32) -> Element {
    let (face, object) = (input.inspected.face, input.object);
    let shown = if input.room {
        doors::face(face, object.doors.as_ref(), inner, input.card)
    } else {
        upright(face, "face", inner, input.card)
    };
    let evidence = object.evidence.map(evidence_text);
    shown
        .children(exhaust::badge(object, inner, input.data))
        .children(evidence.map(|label| corner_badge(&label, inner, 0.0)))
}

/// The face `name`, upright and `inner` points wide.
pub(super) fn upright(face: FaceId, name: &str, inner: f32, card: Card) -> Element {
    Element {
        shows: Some(Shown::Face(face, FaceSize::Full)),
        ..Element::new(Role::Region)
    }
    .name(name)
    .width(inner)
    .height(inner * card.height / card.width)
}
