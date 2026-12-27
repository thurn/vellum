//! A card read as the face that a player proposes to cast it as, before it moves to the stack.
//!
//! Implements: none. The rules crate's `casting` holds the rules of proposing a spell (see CR 601.3e).

use vellum_card::FaceIx;

use crate::layout::Layout;
use crate::state::State;

impl<L: Layout> State<L> {
    /// This state with `face` up on the card in `slot`, which stays in its zone: a scratch copy in
    /// which to ask whether a cost that reads the spell's characteristics can be paid, as "that
    /// each share a color with it" does. An Adventure or another alternative face may have other
    /// colors than the card does in a hand.
    #[cold]
    #[inline(never)]
    pub fn proposed_as(&self, slot: L::Slot, face: FaceIx) -> Box<State<L>> {
        let mut proposed = Box::new(self.clone());
        proposed.object_mut(slot).face = face;
        proposed
    }
}
