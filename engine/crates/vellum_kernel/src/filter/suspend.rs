//! Which cards in exile are suspended.
//!
//! Implements: CR 702.62b
//!
//! [CR 702.62b](https://yawgatog.com/resources/magic-rules/#R70262b): "A card is “suspended” if
//! it's in the exile zone, has suspend, and has a time counter on it."

use vellum_card::{Ability, CounterKind, Zone};

use crate::layout::{Layout, Number as _};
use crate::memos::ObjectMarks;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Whether the card in `slot` is suspended, whoever owns it and whatever exiled it
    /// (CR 702.62b): in exile, with suspend ([`State::has_suspend`]) and a time counter.
    #[cold]
    #[inline(never)]
    pub fn is_suspended(&self, t: &GameTable, slot: L::Slot) -> bool {
        let object = self.object(slot);
        object.zone() == Zone::Exile
            && !self.counters_of(slot, CounterKind::Time).is_zero()
            && self.has_suspend(t, slot)
    }

    /// Whether the object in `slot` has suspend, wherever it is: the face that is up prints it (a
    /// face-down card has no text) or an effect gave it suspend ([`ObjectMarks::SUSPEND`]).
    ///
    /// Suspend is the keyword that does so (see CR 702.62a).
    #[cold]
    #[inline(never)]
    pub fn has_suspend(&self, t: &GameTable, slot: L::Slot) -> bool {
        self.marks(slot).contains(ObjectMarks::SUSPEND)
            || !self.object(slot).face().is_face_down()
                && (self.copiable(slot).face(t).abilities.iter()).any(Ability::is_suspend_trigger)
    }
}
