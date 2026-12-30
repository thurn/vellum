//! What a permanent was doing, what was on it, and where it was cast from, as it left the
//! battlefield, in one byte.
//!
//! Implements: none. Stores snapshots requested by the rules.

use super::LastKnown;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::memos::ObjectMarks;
use crate::object::ObjectRef;
use crate::state::{State, Zone};

/// Whether the permanent of a [`LastKnown`] row was attacking, had attacked, was modified, was
/// suspected or was tapped, in the byte a `bool` of whether it was attacking took: a row that
/// says only that it is attacking hashes as it did with the `bool`. The high three bits hold the zone
/// it was cast from ([`Standing::zone_code`]), or 0 for a permanent that remembers none. An object
/// that was no permanent, a card in a graveyard or a spell, has [`Standing::ELSEWHERE`] in those
/// bits and its zone's code in the lowest three, since nothing else here can be said of it. A
/// token that was not cast remembers no zone, so its row keeps its owner in the high three bits
/// instead: one more than the owner's seat ([`LastKnown::token_owner`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Standing(u8);

impl Standing {
    /// It was an attacking creature (see CR 508.1k): "It remains an attacking creature until
    /// it’s removed from combat or the combat phase ends, whichever comes first."
    pub const ATTACKING: Standing = Standing(1 << 0);
    /// It was modified (see CR 700.9): "A permanent is modified if it has one or more counters
    /// on it (see rule 122), if it is equipped (see rule 301.5), or if it is enchanted by an
    /// Aura that is controlled by that permanent’s controller".
    pub const MODIFIED: Standing = Standing(1 << 1);
    /// It was declared as an attacker in the combat it left during
    /// ([`crate::memos::ObjectMarks::ATTACKED_THIS_COMBAT`]).
    pub const ATTACKED_THIS_COMBAT: Standing = Standing(1 << 2);
    /// It was suspected (see CR 701.60b): "Suspected is a designation a permanent can have."
    pub const SUSPECTED: Standing = Standing(1 << 3);
    /// It was tapped (see CR 608.2h: "the effect uses the object's last known information").
    pub const TAPPED: Standing = Standing(1 << 4);
    /// It was a spell on the stack: a flag only of a row of an object off the battlefield, which has
    /// none of the others.
    const SPELL: Standing = Standing(1 << 3);

    /// `flag` if `on`, else none.
    #[inline]
    #[must_use]
    pub const fn when(on: bool, flag: Standing) -> Standing {
        if on { flag } else { Standing(0) }
    }

    /// Everything that either says.
    #[inline]
    #[must_use]
    pub const fn union(self, other: Standing) -> Standing {
        Standing(self.0 | other.0)
    }

    /// The first of the bits that hold the zone it was cast from.
    const ZONE_SHIFT: u32 = 5;

    /// What the zone's bits hold for an object that was not on the battlefield.
    const ELSEWHERE: u8 = 7;

    /// The number that the three bits keep for a zone a spell can be cast from, and 0 for any
    /// other.
    const fn zone_code(zone: Zone) -> u8 {
        match zone {
            Zone::Library => 1,
            Zone::Hand => 2,
            Zone::Graveyard => 3,
            Zone::Exile => 4,
            Zone::Command => 5,
            Zone::Outside => 6,
            Zone::Battlefield | Zone::Stack | Zone::Nowhere | Zone::Merged | Zone::Ante => 0,
        }
    }

    /// The same, for a permanent whose spell was cast from `zone` ([`State::cast_from`]).
    #[inline]
    #[must_use]
    pub const fn cast_from(self, zone: Option<Zone>) -> Standing {
        let low = self.0 & ((1 << Standing::ZONE_SHIFT) - 1);
        match zone {
            Some(zone) => Standing(low | Standing::zone_code(zone) << Standing::ZONE_SHIFT),
            None => Standing(low),
        }
    }

    /// The same, for a token that `owner` owns.
    #[inline]
    #[must_use]
    const fn token_owned_by(self, owner: Option<Seat>) -> Standing {
        let low = self.0 & ((1 << Standing::ZONE_SHIFT) - 1);
        match owner {
            Some(seat) => Standing(low | (seat.get() + 1) << Standing::ZONE_SHIFT),
            None => Standing(low),
        }
    }

    /// What is kept of an object that was not on the battlefield, cast from `zone` if it is a
    /// spell.
    const fn elsewhere(zone: Option<Zone>) -> Standing {
        let code = match zone {
            Some(zone) => Standing::zone_code(zone),
            None => 0,
        };
        Standing(Standing::ELSEWHERE << Standing::ZONE_SHIFT | code)
    }

    const fn is_elsewhere(self) -> bool {
        self.0 >> Standing::ZONE_SHIFT == Standing::ELSEWHERE
    }

    /// Whether it was a permanent with `flag`.
    #[inline]
    const fn says(self, flag: Standing) -> bool {
        self.0 & flag.0 != 0 && !self.is_elsewhere()
    }
}

impl<L: Layout> LastKnown<L> {
    /// Whether it was an attacking creature as it left.
    #[inline]
    pub fn was_attacking(&self) -> bool {
        self.standing.says(Standing::ATTACKING)
    }

    /// Whether it was declared as an attacker in the combat it left during. Kept in a game with a
    /// card that asks ([`crate::table::Capability::AttackedThisCombat`]).
    #[inline]
    pub fn attacked_this_combat(&self) -> bool {
        self.standing.says(Standing::ATTACKED_THIS_COMBAT)
    }

    /// Whether it was cast from `zone`. False of one that does not remember its zone, and of one
    /// cast from the hand of a player who then lost control of the spell.
    #[inline]
    pub fn was_cast_from(&self, zone: Zone) -> bool {
        if self.is_token() && !self.was_cast() {
            return false;
        }
        let code = Standing::zone_code(zone);
        let kept = if self.standing.is_elsewhere() {
            self.standing.0 & 0b111
        } else {
            self.standing.0 >> Standing::ZONE_SHIFT
        };
        code != 0 && kept == code
    }

    /// The owner of a token permanent, which the token loses as it ceases to exist (see CR
    /// 704.5d). `None` for a card, whose slot keeps its owner. A token that was cast, as a copy
    /// of a permanent card is (see CR 608.3f), keeps its zone instead, and its owner is read as
    /// its controller, the player who cast it. "Its owner shuffles it into their
    /// library" still asks for a token's owner then (see CR 701.24c).
    #[inline]
    pub fn token_owner(&self) -> Option<Seat> {
        if !self.is_token() || self.standing.is_elsewhere() {
            return None;
        }
        if self.was_cast() {
            return Some(self.derived.controller);
        }
        let code = self.standing.0 >> Standing::ZONE_SHIFT;
        Seat::ALL.get(usize::from(code).checked_sub(1)?).copied()
    }

    /// Whether it was a spell on the stack.
    pub fn was_spell(&self) -> bool {
        self.standing.is_elsewhere() && self.standing.0 & Standing::SPELL.0 != 0
    }

    /// Whether it was a permanent, not a card or a spell in another zone.
    #[inline]
    pub fn was_permanent(&self) -> bool {
        !self.standing.is_elsewhere()
    }

    /// Whether it was suspected as it left (see CR 701.60b).
    #[inline]
    pub fn was_suspected(&self) -> bool {
        self.standing.says(Standing::SUSPECTED)
    }

    /// Whether it was tapped as it left.
    #[inline]
    pub fn was_tapped(&self) -> bool {
        self.standing.says(Standing::TAPPED)
    }

    /// Whether it was modified as it left (see CR 700.9). Kept in a game with a card that asks
    /// ([`crate::table::Capability::ReadsModified`]).
    #[inline]
    pub fn was_modified(&self) -> bool {
        self.standing.says(Standing::MODIFIED)
    }
}

impl<L: Layout> State<L> {
    /// What the row of the permanent in `slot` keeps of its standing as it leaves: whether it is
    /// attacking, attacked this combat, is suspected and is tapped, and the zone it was cast from.
    /// Of an object in another zone, that zone alone.
    #[inline]
    pub(super) fn standing(&self, slot: L::Slot) -> Standing {
        if self.object(slot).zone() != Zone::Battlefield {
            let spell = self.object(slot).zone() == Zone::Stack;
            return Standing::elsewhere(self.cast_from_own(slot))
                .union(Standing::when(spell, Standing::SPELL));
        }
        let marks = self.marks(slot);
        let attacked = marks.contains(ObjectMarks::ATTACKED_THIS_COMBAT);
        let suspected = marks.contains(ObjectMarks::SUSPECTED);
        let tapped = self.object(slot).is_tapped();
        let standing = Standing::when(self.object(slot).is_attacking(), Standing::ATTACKING)
            .union(Standing::when(attacked, Standing::ATTACKED_THIS_COMBAT))
            .union(Standing::when(suspected, Standing::SUSPECTED))
            .union(Standing::when(tapped, Standing::TAPPED));
        if self.object(slot).is_token() && !self.was_cast(slot) {
            standing.token_owned_by(self.object(slot).owner())
        } else {
            standing.cast_from(self.cast_from_own(slot))
        }
    }

    /// Says in the row of `object`, a permanent still on the battlefield, that it is blocking.
    /// Nothing without a row.
    pub fn note_blocking(&mut self, object: ObjectRef<L>) {
        let row = (self.last_known.as_mut_slice().iter_mut()).find(|row| row.object() == object);
        if let Some(row) = row {
            row.damaged_and_bearer = row.damaged_and_bearer.with_blocking();
        }
    }

    /// Says in the row of `object`, a permanent still on the battlefield, whether it is
    /// modified. Nothing without a row.
    pub fn note_modified(&mut self, object: ObjectRef<L>, modified: bool) {
        let row = (self.last_known.as_mut_slice().iter_mut()).find(|row| row.object() == object);
        if let Some(row) = row {
            let rest = Standing(row.standing.0 & !Standing::MODIFIED.0);
            row.standing = rest.union(Standing::when(modified, Standing::MODIFIED));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Standing;
    use crate::state::Zone;

    #[test]
    fn a_row_of_a_card_or_a_spell_says_nothing_of_a_permanent() {
        let all = [
            Standing::ATTACKING,
            Standing::MODIFIED,
            Standing::ATTACKED_THIS_COMBAT,
            Standing::SUSPECTED,
            Standing::TAPPED,
        ];
        let zones = [
            Zone::Library,
            Zone::Hand,
            Zone::Graveyard,
            Zone::Exile,
            Zone::Command,
        ];
        for zone in zones.map(Some).into_iter().chain([None]) {
            let card = Standing::elsewhere(zone);
            assert!(card.is_elsewhere(), "{zone:?}");
            assert!(all.iter().all(|&flag| !card.says(flag)), "{zone:?}");
            for flag in all {
                let permanent = flag.cast_from(zone);
                assert!(!permanent.is_elsewhere(), "{zone:?}");
                assert!(permanent.says(flag), "{zone:?}");
            }
        }
    }
}
