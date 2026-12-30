//! Whether an object is double-faced ([`Filter::DoubleFaced`](vellum_card::Filter::DoubleFaced)),
//! and whether it is a transformed permanent
//! ([`Filter::Transformed`](vellum_card::Filter::Transformed)).
//!
//! Implements: CR 701.27h, CR 712.1

use vellum_card::FaceIx;
use vellum_card::definition::Shape;

use crate::effects::Payload;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The shape of the card or token that represents the object in `slot`, whatever it is a copy
    /// of: a copy effect changes an object's characteristics, not the card it is.
    fn shape_of_its_own(&self, t: &GameTable, slot: L::Slot) -> Shape {
        let object = self.object(slot);
        let card = if object.is_token() {
            self.really(slot).unwrap_or(object.card)
        } else {
            self.card_really_is(slot)
        };
        t.def(card).shape
    }

    /// Whether the object in `slot` is represented by a double-faced card or token ([CR 712.1]): "A
    /// double-faced card has a Magic card face on one side and a full Magic card face on the
    /// other." A card that is a copy of another permanent, or is face down, has as many as it had.
    ///
    /// [CR 712.1]: https://yawgatog.com/resources/magic-rules/#R7121
    #[cold]
    #[inline(never)]
    pub fn is_double_faced(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.shape_of_its_own(t, slot).is_double_faced()
    }

    /// Whether the object in `slot` is a transformed permanent ([CR 701.27h]): "This phrase refers
    /// to a double-faced permanent on the battlefield with its back face up. A permanent with its
    /// front face up is never considered a transformed permanent, even if it had its back face up
    /// previously. Similarly, an object represented by more than one card, such as a melded or
    /// merged permanent, is never considered a transformed permanent". A modal double-faced
    /// permanent is none either, by the rulings of the cards that ask.
    ///
    /// A permanent that became a copy records the copied face as the one that is up, so it has
    /// transformed only if another face is up since.
    ///
    /// [CR 701.27h]: https://yawgatog.com/resources/magic-rules/#R70127h
    #[cold]
    #[inline(never)]
    pub fn is_transformed(&self, t: &GameTable, slot: L::Slot) -> bool {
        let object = self.object(slot);
        if !object.on_battlefield() || self.shape_of_its_own(t, slot) != Shape::Transforming {
            return false;
        }
        let front = match self.effects.latest_copy(slot).map(|e| e.payload) {
            Some(Payload::Copy(values)) if self.really(slot).is_some() => values.face_up(),
            _ => FaceIx::FRONT,
        };
        let face = object.face();
        !face.is_face_down()
            && face != front
            && self.copiable(slot).merged_faces(t).next().is_none()
    }
}
