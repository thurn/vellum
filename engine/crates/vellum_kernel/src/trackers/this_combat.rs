//! The kinds of attacker each player declared in the current combat phase, which the end of that
//! phase forgets where the counts beside them last the turn.
//!
//! Implements: none. Stores the combat's activity that card abilities query.

use vellum_card::{Filter, Span};

use super::Count;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Table as _};
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Notes which of the kinds of attacker the cards of the game ask about the creature in
    /// `slot` is, as `player` declares it, for the rest of the combat phase. In a game whose cards
    /// ask only about the turn's attackers it writes nothing. [`Full`] as
    /// [`State::note_attacker_kinds`] is, which calls it.
    pub(super) fn note_combat_attacker(
        &mut self,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
    ) -> Result<(), Full> {
        let count = Count::AttackerKindsThisCombat;
        if t.tally_place(count, Span::ThisTurn).is_none() {
            return Ok(());
        }
        let filters = t.tallies().attack_filters();
        self.note_kinds_of(t, count, filters, player, (slot, player))
    }

    /// Whether `player` declared an attacker this combat that `filter` accepted as it was
    /// declared, for a filter some card of the game asks about
    /// ([`super::Tallies::attack_filters`]).
    pub fn attacked_with_kind_this_combat(
        &self,
        t: &GameTable,
        filter: &Filter,
        player: Seat,
    ) -> bool {
        self.noted_kind(
            t,
            Count::AttackerKindsThisCombat,
            t.tallies().attack_filters(),
            filter,
            player,
        )
    }

    /// Forgets the kinds of attacker declared this combat, as the combat phase ends. In a game
    /// whose cards do not ask it costs one load of the table.
    #[inline]
    pub fn forget_combat_attackers(&mut self, t: &GameTable) {
        if let Some(place) = t.tally_place(Count::AttackerKindsThisCombat, Span::ThisTurn) {
            for row in self.trackers.counts.as_mut_slice() {
                if let Some(kinds) = row.as_mut().get_mut(usize::from(place)) {
                    *kinds = L::Count::ZERO;
                }
            }
        }
    }
}
