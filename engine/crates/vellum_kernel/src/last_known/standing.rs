//! What a permanent was doing, what was on it, and where it was cast from, as it left the
//! battlefield, in one byte.
//!
//! Implements: none. Stores snapshots requested by the rules.

use super::LastKnown;
use crate::layout::{Layout, Queue as _};
use crate::memos::ObjectMarks;
use crate::object::ObjectRef;
use crate::state::{State, Zone};

/// Whether the permanent of a [`LastKnown`] row was attacking, had attacked, was modified, was
/// suspected or was tapped, in the byte a `bool` of whether it was attacking took: a row that
/// says only that it is attacking hashes as it did with the `bool`. The high three bits hold the zone
/// it was cast from ([`Standing::zone_code`]), or 0 for a permanent that remembers none.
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

    /// The number that the three bits keep for a zone a spell can be cast from, and 0 for any
    /// other.
    const fn zone_code(zone: Zone) -> u8 {
        match zone {
            Zone::Library => 1,
            Zone::Hand => 2,
            Zone::Graveyard => 3,
            Zone::Exile => 4,
            Zone::Command => 5,
            Zone::Battlefield | Zone::Stack | Zone::Nowhere | Zone::Merged => 0,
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
}

impl<L: Layout> LastKnown<L> {
    /// Whether it was an attacking creature as it left.
    #[inline]
    pub fn was_attacking(&self) -> bool {
        self.standing.0 & Standing::ATTACKING.0 != 0
    }

    /// Whether it was declared as an attacker in the combat it left during. Kept in a game with a
    /// card that asks ([`crate::table::Capability::AttackedThisCombat`]).
    #[inline]
    pub fn attacked_this_combat(&self) -> bool {
        self.standing.0 & Standing::ATTACKED_THIS_COMBAT.0 != 0
    }

    /// Whether it was cast from `zone`. False of one that does not remember its zone, and of one
    /// cast from the hand of a player who then lost control of the spell.
    #[inline]
    pub fn was_cast_from(&self, zone: Zone) -> bool {
        let code = Standing::zone_code(zone);
        code != 0 && self.standing.0 >> Standing::ZONE_SHIFT == code
    }

    /// Whether it was suspected as it left (see CR 701.60b).
    #[inline]
    pub fn was_suspected(&self) -> bool {
        self.standing.0 & Standing::SUSPECTED.0 != 0
    }

    /// Whether it was tapped as it left.
    #[inline]
    pub fn was_tapped(&self) -> bool {
        self.standing.0 & Standing::TAPPED.0 != 0
    }

    /// Whether it was modified as it left. Kept only of what a cost sacrificed, in a game
    /// with a card that asks ([`crate::table::Capability::ReadsModified`]).
    #[inline]
    pub fn was_modified(&self) -> bool {
        self.standing.0 & Standing::MODIFIED.0 != 0
    }
}

impl<L: Layout> State<L> {
    /// The zone the row of the permanent in `slot` says it was cast from. None for one cast from
    /// the hand of a player who then lost control of the spell: "if you cast it from your hand" is
    /// false of it, and the row has no other place to say so.
    fn known_cast_from(&self, slot: L::Slot) -> Option<Zone> {
        (self.cast_from(slot))
            .filter(|&zone| zone != Zone::Hand || self.spell_taken_from(slot).is_none())
    }

    /// What the row of the permanent in `slot` keeps of its standing as it leaves: whether it is
    /// attacking, attacked this combat, is suspected and is tapped, and the zone it was cast from.
    #[inline]
    pub(super) fn standing(&self, slot: L::Slot) -> Standing {
        let marks = self.marks(slot);
        let attacked = marks.contains(ObjectMarks::ATTACKED_THIS_COMBAT);
        let suspected = marks.contains(ObjectMarks::SUSPECTED);
        let tapped = self.object(slot).is_tapped();
        Standing::when(self.object(slot).is_attacking(), Standing::ATTACKING)
            .union(Standing::when(attacked, Standing::ATTACKED_THIS_COMBAT))
            .union(Standing::when(suspected, Standing::SUSPECTED))
            .union(Standing::when(tapped, Standing::TAPPED))
            .cast_from(self.known_cast_from(slot))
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
