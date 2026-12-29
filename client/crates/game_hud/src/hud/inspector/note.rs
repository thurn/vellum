//! The notes under the inspected card: a heading over a dim line that explains it.

use game_table::faces::{ListedFace, casts_face_down};
use game_table::words::Words;
use kit_base::tokens::{color, space, type_style};
use kit_ui::element::{Element, column, text};
use vellum_messages::Msg;
use vellum_protocol::protocol::{CastingName, Facing, ObjectId, ObjectView, PlayerView, TargetRef};

/// The note under a card of the viewer's library that the opponent cannot see
/// (`ObjectView::private`), in Arena's words beside a hovered card of a private look
/// (yvNZVakbnrQ 34:30.5, 19:37.5): a heading over a dim line, as a condition's progress is.
pub(super) fn private(inner: f32, words: &Words) -> Element {
    let (title, line) = (
        Msg::hud_inspector_private(),
        Msg::hud_inspector_private_hidden(),
    );
    note((&title, &line), inner, words)
}

/// Whether `object` is face down and the card behind it, whose `face` its viewer reads, has
/// disguise.
pub(super) fn is_disguised(object: &ObjectView, face: Option<&ListedFace>) -> bool {
    let rules = face.and_then(|face| face.text.rules.as_deref());
    object.facing == Facing::Down && rules.and_then(casts_face_down) == Some(CastingName::Disguise)
}

/// The note under the card with disguise behind a face-down card the viewer controls
/// (`VBLoMG5n7uQ` 18:24.0, beside the card).
pub(super) fn disguise(inner: f32, words: &Words) -> Element {
    let (title, line) = (
        Msg::hud_inspector_disguise(),
        Msg::hud_inspector_disguise_reminder(),
    );
    note((&title, &line), inner, words)
}

/// A `title` over a dim `line`.
fn note((title, line): (&Msg, &Msg), inner: f32, words: &Words) -> Element {
    column()
        .gap(space::S)
        .child(
            text(&words.format(title))
                .style(type_style::BODY)
                .max_width(inner),
        )
        .child(
            text(&words.format(line))
                .style(type_style::BODY)
                .color(color::TEXT_DIM)
                .max_width(inner),
        )
}

/// A shield is visible on both its chosen source and the permanent it protects.
pub(super) fn damage(view: &PlayerView, slot: ObjectId) -> Vec<Msg> {
    view.damage_effects
        .iter()
        .filter(|effect| {
            effect.source == Some(slot) || effect.protected == Some(TargetRef::Object { slot })
        })
        .map(|effect| effect.line.clone())
        .collect()
}
