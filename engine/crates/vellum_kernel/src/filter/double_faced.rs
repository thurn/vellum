//! Whether an object is double-faced ([`Filter::DoubleFaced`](vellum_card::Filter::DoubleFaced)),
//! and whether it is a transformed permanent
//! ([`Filter::Transformed`](vellum_card::Filter::Transformed)).
//!
//! Implements: CR 701.27h, CR 712.1

use vellum_card::FaceIx;
use vellum_card::definition::Shape;

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// The shape of the card or token that represents the object in `slot`, whatever it is a copy
    /// of ([`State::own_card`]).
    fn shape_of_its_own(&self, t: &GameTable, slot: L::Slot) -> Shape {
        t.def(self.own_card(slot)).shape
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
    /// A permanent that is a copy shows the face it copied, and it is transformed if its own back
    /// face is up ([`State::own_face`]).
    ///
    /// [CR 701.27h]: https://yawgatog.com/resources/magic-rules/#R70127h
    #[cold]
    #[inline(never)]
    pub fn is_transformed(&self, t: &GameTable, slot: L::Slot) -> bool {
        let object = self.object(slot);
        if !object.on_battlefield() || self.shape_of_its_own(t, slot) != Shape::Transforming {
            return false;
        }
        !object.face().is_face_down()
            && self.own_face(slot) == FaceIx::BACK
            && self.pile(slot).next().is_none()
    }
}
