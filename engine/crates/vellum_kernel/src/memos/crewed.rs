//! What a creature was tapped this turn to crew or saddle, and what crewed a Vehicle.
//!
//! Implements: none. Keeps what the rules' crew and saddle costs note.

use crate::layout::{Layout, Number as _, Queue as _};
use crate::state::State;

use super::{Link, LinkKind, Memo};

impl<L: Layout> State<L> {
    /// Whether the creature in `slot` crewed or saddled this turn the object `x` stands for
    /// ([`crate::filter::object_as_x`]). With no such creature in the game, one AND.
    pub(crate) fn mounted(&self, slot: L::Slot, x: u32) -> bool {
        Link::of_x(x).is_some_and(|mount| {
            (self.memos).has(LinkKind::Mounted.kinds(), slot, Memo::Mounted(mount))
        })
    }

    /// Whether the creature in `slot` was tapped this turn for the crew cost of the object `x`
    /// stands for ([`Memo::Crewed`]). With no such creature in the game, one AND.
    pub(crate) fn crewed(&self, slot: L::Slot, x: u32) -> bool {
        Link::of_x(x).is_some_and(|vehicle| {
            (self.memos).has(LinkKind::CrewOf.kinds(), slot, Memo::Crewed(vehicle))
        })
    }

    /// How many creatures crewed the Vehicle in `slot` this turn ([`Memo::CrewedBy`]), wherever
    /// they are now. With no such memo in the game, one AND.
    pub fn crewers(&self, slot: L::Slot) -> u8 {
        let crews = (self.memos.of(LinkKind::Crewed.kinds()).iter())
            .filter(|e| e.slot == slot && matches!(e.memo, Memo::CrewedBy(_)));
        u8::try_from(crews.count()).unwrap_or(u8::MAX)
    }

    /// The kinds of creature that crewed the Vehicle in `slot` this turn
    /// ([`Memo::CrewedByKinds`]). With no such memo in the game, one AND.
    pub fn crewer_kinds(&self, slot: L::Slot) -> L::Count {
        (self.memos)
            .find(LinkKind::Crewed.kinds(), slot, |memo| {
                if let Memo::CrewedByKinds(kinds) = memo {
                    Some(kinds)
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    /// Adds `kinds`, those of a creature just tapped to crew the Vehicle in `slot`, to the ones
    /// it remembers ([`Memo::CrewedByKinds`]). A creature of no kind leaves nothing.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_crewer_kinds(
        &mut self,
        slot: L::Slot,
        kinds: L::Count,
    ) -> Result<(), crate::fixed::Full> {
        if kinds.is_zero() {
            return Ok(());
        }
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::CrewedByKinds(before) = &mut e.memo
            {
                *before = L::Count::try_from_i64(before.to_i64() | kinds.to_i64())
                    .ok_or(crate::fixed::Full::here())?;
                return Ok(());
            }
        }
        self.remember(slot, Memo::CrewedByKinds(kinds))
    }
}
