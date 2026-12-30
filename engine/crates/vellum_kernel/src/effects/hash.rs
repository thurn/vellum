//! How the Effects store and its entries hash, so that a canonical hash of two states of the
//! same game agrees ([`crate::repeats`]).
//!
//! Implements: none. Hashes stored effects.

use crate::ids::SlotId;
use crate::layout::{Layout, Queue};

use super::{Affects, ContinuousEffect, Effects, Payload};

/// The variant and its fields, as a derived `Hash` would; a canonical hash reads an object's
/// incarnation as how long ago it was current ([`crate::repeats`]).
impl<L: Layout> std::hash::Hash for Affects<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        std::mem::discriminant(self).hash(h);
        match *self {
            Affects::Object { slot, incarnation } => {
                slot.hash(h);
                crate::repeats::reference(slot.index(), incarnation).hash(h);
            }
            Affects::Player(seat) => seat.hash(h),
            Affects::Set(set) => set.hash(h),
            Affects::Game => {}
        }
    }
}

/// The fields in order, as a derived `Hash` would; a canonical hash reads the timestamp as
/// its rank ([`crate::repeats`]).
impl<L: Layout> std::hash::Hash for ContinuousEffect<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let ContinuousEffect {
            source,
            timestamp,
            duration,
            affected,
            payload,
        } = self;
        source.hash(h);
        crate::repeats::timestamp(*timestamp, true).hash(h);
        duration.hash(h);
        affected.hash(h);
        payload.hash(h);
    }
}

/// The entries, and the members of each set one names: the kinds and the players' rules
/// are indices of them, and a hash of a state is a hash of the game.
impl<L: Layout> std::hash::Hash for Effects<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.entries.hash(h);
        for e in self.entries.iter() {
            if let Affects::Set(set) = e.affected {
                self.sets.members(set).hash(h);
            } else if let Payload::RuleAmong(_, Some(set), _) = e.payload {
                self.sets.members(set).hash(h);
            }
        }
    }
}
