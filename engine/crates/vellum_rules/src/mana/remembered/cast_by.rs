//! The zone that mana for spells cast "from anywhere other than your hand" reads, where a player
//! casts a card of another player's hand.
//!
//! Implements: none. Gives the zone that a restriction on mana is compared with.

use crate::continuous::rule_change::played_from;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

use super::Paying;

impl<L: Layout> Paying<L> {
    /// The same payment by `player`, for whom a card in another player's hand is cast "from anywhere
    /// other than your hand" ([`played_from`]).
    #[inline]
    pub(crate) fn cast_by(mut self, s: &State<L>, t: &GameTable, player: Seat) -> Self {
        self.set_caster(s, t, player);
        self
    }

    /// [`Paying::cast_by`] in place, for the search's main path: a payment is large to copy.
    #[inline]
    pub(crate) fn set_caster(&mut self, s: &State<L>, t: &GameTable, player: Seat) {
        self.caster = Some(player);
        // Only mana that asks where a spell is cast from reads it.
        if t.can(Capability::RemembersCastZone)
            && self.from == Some(Zone::Hand)
            && let Some(slot) = self.card_at
        {
            self.from = Some(played_from(s, player, slot));
        }
    }
}

/// The zone the spell in `slot` was cast from, or [`Zone::Outside`] for a hand that is not its
/// controller's own.
pub(super) fn cast_from<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<Zone> {
    s.cast_from_own(slot)
        .or_else(|| s.cast_from(slot).map(|_| Zone::Outside))
}
