//! Whether an object has an Adventure ([`Filter::HasAdventure`](vellum_card::Filter::HasAdventure))
//! or enchant creature ([`Filter::EnchantsCreature`](vellum_card::Filter::EnchantsCreature)).
//!
//! Implements: CR 716.2a, CR 716.2b

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Whether the object in `slot` has an Adventure ([CR 716.2a]): "it refers to an object that has
    /// the alternative characteristics of an Adventure spell, even if the object currently doesn’t
    /// use them." A spell cast as an Adventure is the Adventure itself and does not have one (see
    /// CR 716.3b). An object that is a copy has what it copies has ([CR 716.2b]): "The existence and
    /// values of these alternative characteristics are part of the object’s copiable values." A
    /// face-down object has "no text" (see CR 708.2a), so none.
    ///
    /// [CR 716.2a]: https://yawgatog.com/resources/magic-rules/#R7162a
    /// [CR 716.2b]: https://yawgatog.com/resources/magic-rules/#R7162b
    #[cold]
    #[inline(never)]
    pub fn has_adventure(&self, t: &GameTable, slot: L::Slot) -> bool {
        !self.object(slot).face().is_face_down() && self.definition(slot).face(t).has_adventure
    }

    /// Whether the object in `slot` is an Aura with enchant creature, a copiable value of it
    /// (see CR 303.4a). A face-down object has none (see CR 708.2a).
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "the enchant ability is of the printed face"
    )]
    pub fn enchants_creature(&self, t: &GameTable, slot: L::Slot) -> bool {
        !self.object(slot).face().is_face_down()
            && self.definition(slot).face(t).enchants_creature()
    }
}
