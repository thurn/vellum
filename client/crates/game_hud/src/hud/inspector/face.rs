//! The picture of the inspected card at the top of its panel.

use game_art::badges::evidence_text;
use kit_base::data::Card;
use kit_frame::frame::Role;
use kit_ui::element::{Element, Justify, Shown, row};
use kit_ui::input::{FaceId, FaceSize};
use kit_ui::widgets::card_chooser::corner_badge;

use super::view::CardInputs;
use super::{doors, marked};

impl CardInputs<'_> {
    /// The width of the face in the panel.
    pub(super) fn face_width(&self) -> f32 {
        let pad = self.data.pad / (self.data.stage_height / self.area.height);
        (self.place.panel_width - 2.0 * pad).min(self.face_most)
    }

    /// Makes a panel `actual_height` tall, which no slot can hold, fit in `most`: a copy of a
    /// land can list more lines than the window has room for under a full-size face. The face
    /// shrinks first, down to its readable width, and then the panel widens so that its lines wrap
    /// less. Returns whether anything changed, so that the panel must be laid out again.
    pub(super) fn fit_height(&mut self, actual_height: f32, most: f32) -> bool {
        let over = actual_height - most;
        if over <= 0.0 {
            return false;
        }
        let face = self.face_width();
        if face > self.data.readable_face {
            let aspect = self.card.height / self.card.width;
            self.face_most = (face - over / aspect).floor().max(self.data.readable_face);
            return true;
        }
        let step = self.data.narrow_step / (self.data.stage_height / self.area.height);
        let wider = (self.place.panel_width + step).min(self.area.width);
        if wider > self.place.panel_width {
            // Keep the face its size in the wider panel.
            self.face_most = face;
            self.place.panel_width = wider;
            return true;
        }
        // On a narrow phone at an enlarged font scale, widening stops at the screen edge while
        // the wrapped lines still need a few points more room to stay clear of controls.
        let min_face = self.data.readable_face * 0.5;
        if face > min_face {
            let aspect = self.card.height / self.card.width;
            self.face_most = (face - over / aspect).floor().max(min_face);
            return true;
        }
        false
    }

    /// Narrows the panel by a step, its face with it, down to a face that can still be read.
    /// Returns false once it is that narrow.
    pub(super) fn narrow(&mut self) -> bool {
        let per_point = self.data.stage_height / self.area.height;
        let least = self.data.readable_face + 2.0 * self.data.pad / per_point;
        let next = (self.place.panel_width - self.data.narrow_step / per_point).max(least);
        if next >= self.place.panel_width {
            return false;
        }
        self.place.panel_width = next;
        true
    }
}

/// The inspected card's face in a panel whose lines are `inner` points wide, centered among
/// them where [`CardInputs::fit_height`] has shrunk it.
pub(super) fn centered(input: &CardInputs<'_>, inner: f32) -> Element {
    let width = input.face_width();
    if width < inner {
        row()
            .justify_content(Justify::Center)
            .passes(true)
            .child(card(input, width))
    } else {
        card(input, width)
    }
}

/// The inspected card's face `inner` points wide, on its side for a split card whose halves lie so, with the badges it has.
pub(super) fn card(input: &CardInputs<'_>, inner: f32) -> Element {
    let (face, object) = (input.inspected.face, input.object);
    let shown = if input.sideways {
        doors::face(face, object.doors.as_ref(), inner, input.card)
    } else {
        upright(face, "face", inner, input.card)
    };
    // No card has both, and a face has one place for a number at its left edge.
    let count = (object.evidence.map(evidence_text))
        .or_else(|| object.undergrowth.map(|count| count.to_string()));
    shown
        .children(
            marked::exhaust(object, inner, input.data)
                .or_else(|| marked::party(object, inner, input.data)),
        )
        .children(count.map(|label| corner_badge(&label, inner, 0.0)))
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
