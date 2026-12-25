//! The kinds of attacker each player declared in the current combat phase, which the end of that
//! phase forgets where the counts beside them last the turn.
//!
//! Implements: none. Stores the combat's activity that card abilities query.

use vellum_card::{Filter, Span};

use super::Count;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Table as _};
use crate::state::State;
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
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

    /// Forgets the kinds of attacker declared this combat, and which creatures they were, as the
    /// combat phase ends. In a game whose cards do not ask it costs two loads of the table.
    #[inline]
    pub fn forget_combat_attackers(&mut self, t: &GameTable) {
        if t.can(Capability::AttackedThisCombat) {
            self.forget_attacked_this_combat();
        }
        if let Some(place) = t.tally_place(Count::AttackerKindsThisCombat, Span::ThisTurn) {
            for row in self.trackers.counts.as_mut_slice() {
                if let Some(kinds) = row.as_mut().get_mut(usize::from(place)) {
                    *kinds = L::Count::ZERO;
                }
            }
        }
    }
}
