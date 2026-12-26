//! Conditions on who controlled an object, including one that has since moved.

use vellum_card::{Objects, Players};

use crate::layout::Layout;

use super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// "If you controlled it" uses the same controller as "its controller".
    /// A moved target has a saved row. For the objects the last instruction
    /// moved, the controller is in the resolution's registers. After exile the
    /// owner can be a different player ([CR 608.2h]): "if it’s no longer in
    /// that zone ... the effect uses the object’s last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub(super) fn was_controlled_by(&self, names: Objects, players: &Players) -> bool {
        let who = self.players(*players);
        let mut moved = self.moved(names).peekable();
        if moved.peek().is_some() {
            return moved.all(|known| who.contains(known.controller));
        }
        let objects = self.objects(names);
        !objects.is_empty()
            && objects.all(|slot| who.contains(self.controller(slot, names == Objects::Those)))
    }

    /// [`Condition::AnyWasControlledBy`](vellum_card::Condition::AnyWasControlledBy): one of
    /// the objects was, read as [`Self::was_controlled_by`] reads each (see CR 608.2h).
    pub(super) fn any_was_controlled_by(&self, names: Objects, players: &Players) -> bool {
        let who = self.players(*players);
        let mut moved = self.moved(names).peekable();
        if moved.peek().is_some() {
            return moved.any(|known| who.contains(known.controller));
        }
        self.objects(names)
            .any(|slot| who.contains(self.controller(slot, names == Objects::Those)))
    }
}
