//! The counters that the source of an ability had in exile, for the rest of its resolution.
//!
//! Implements: none. Keeps last known information (see CR 608.2h) for the parent module.

use super::Run;
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::Zone;
use crate::table::Capability;

impl<L: Layout> Run<'_, '_, L> {
    /// Keeps the counters on the resolving ability's source, if the source is a card in exile and
    /// among `leaving`, for the instructions after the one that moves it: "draw X
    /// cards, where X is the number of voyage counters on it". One test in a game that gives no
    /// card in exile an ability.
    #[inline]
    pub(crate) fn keep_exiled_source(&mut self, leaving: Bitboard<L::Slot>) {
        if self.game().table.can(Capability::GivesExiledTriggers) {
            self.keep_source_counters(leaving);
        }
    }

    #[cold]
    #[inline(never)]
    fn keep_source_counters(&mut self, leaving: Bitboard<L::Slot>) {
        let Some(source) = self.resolution().source() else {
            return;
        };
        let s = self.state();
        if s.is_current(source)
            && leaving.contains(source.slot)
            && s.object(source.slot).zone() == Zone::Exile
        {
            let counters = s.counters(source.slot).held();
            self.registers.source_counters = Some(Box::new(counters));
        }
    }
}
