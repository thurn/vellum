//! Who put lore counters on a Saga the turn it left the battlefield.
//!
//! Implements: none. Keeps what the rules ask of a Saga that has left.

use super::{KnownFlags, LastKnown};
use crate::ids::Seat;
use crate::layout::Layout;

impl KnownFlags {
    /// Its controller put a lore counter on it the turn it left ([`crate::Memo::LorePutBy`]).
    const CONTROLLER_PUT_LORE: KnownFlags = KnownFlags(1 << 3);
    /// The three bits from this one up are 0, or one more than the seat of a player other than
    /// its controller who put a lore counter on it that turn. With two such players the first in
    /// seat order is kept: the byte has no room for a bit for each of six players, and a wider
    /// field would make every state larger.
    const OTHER_PUT_LORE: u8 = 4;

    /// One more than the seat [`KnownFlags::OTHER_PUT_LORE`] keeps, or 0 for none.
    const fn other_put_lore(self) -> u8 {
        self.0 >> KnownFlags::OTHER_PUT_LORE & 0b111
    }

    /// What a row of a permanent that `controller` controlled keeps once `player` has put a
    /// lore counter on it.
    pub(super) fn with_lore_put(self, player: Seat, controller: Seat) -> KnownFlags {
        if player == controller {
            return self.union(KnownFlags::CONTROLLER_PUT_LORE);
        }
        if self.other_put_lore() != 0 {
            return self;
        }
        self.union(KnownFlags((player.get() + 1) << KnownFlags::OTHER_PUT_LORE))
    }
}

impl<L: Layout> LastKnown<L> {
    /// Whether `player` put a lore counter on it the turn it left.
    pub fn lore_put_by(&self, player: Seat) -> bool {
        if player == self.derived.controller {
            self.flags.contains(KnownFlags::CONTROLLER_PUT_LORE)
        } else {
            self.flags.other_put_lore() == player.get() + 1
        }
    }
}
