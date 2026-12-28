//! In what order the permanents with the supertype world got it, which the world rule compares.
//!
//! Implements: none. Keeps the order that a state-based action reads.

use super::{Kinds, Memo};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{State, Zone};

impl<L: Layout> State<L> {
    /// Brings the order up to date with `worlds`, the phased-in permanents that have the supertype
    /// world now. Each that had none before is newer than every other, and those new in one call
    /// got the supertype at the same time. A permanent that has lost the supertype is forgotten,
    /// so it is new again if it regains it. One that is phased out keeps its place.
    ///
    /// An object's timestamp can't tell this. Permanents that enter together get different
    /// timestamps (see CR 613.7m), and an Aura gets a new one as it is moved.
    ///
    /// The numbers count up from 0 without a gap, so a loop that replaces one world permanent
    /// with another comes back to the same position.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn rank_worlds(&mut self, worlds: Bitboard<L::Slot>) -> Result<(), Full> {
        let lost = self.permanents_in(self.in_zone(Zone::Battlefield));
        let lost = lost.slots() & !worlds;
        let done = self
            .memos
            .end(|e| !(matches!(e.memo, Memo::WorldRank(_)) && lost.contains(e.slot)));
        self.settle_ended(done);
        let mut new = worlds.filter(|slot| self.world_rank(slot).is_none());
        if new.is_empty() {
            return Ok(());
        }
        let mut ranks: Vec<u16> = self.world_ranks().map(|(_, rank)| rank).collect();
        crate::sorting::sort(&mut ranks);
        ranks.dedup();
        let place = |rank| {
            u16::try_from(ranks.partition_point(|&r| r < rank)).expect("fewer ranks than a u16")
        };
        for e in self.memos.entries.as_mut_slice() {
            if let Memo::WorldRank(rank) = &mut e.memo {
                *rank = place(u16::from_le_bytes(*rank)).to_le_bytes();
            }
        }
        let newest = u16::try_from(ranks.len()).expect("fewer ranks than a u16");
        while let Some(slot) = new.min(|slot| slot) {
            new.remove(slot);
            self.remember(slot, Memo::WorldRank(newest.to_le_bytes()))?;
        }
        Ok(())
    }

    /// Those of `worlds`, all in the order [`State::rank_worlds`] keeps, that have had the
    /// supertype world for the shortest time: several if they got it at the same time.
    pub fn newest_worlds(&self, worlds: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        let ranked = || {
            self.world_ranks()
                .filter(|&(slot, _)| worlds.contains(slot))
        };
        let newest = ranked().map(|(_, rank)| rank).max();
        ranked()
            .filter(|&(_, rank)| Some(rank) == newest)
            .map(|(slot, _)| slot)
            .collect()
    }

    fn world_rank(&self, slot: L::Slot) -> Option<u16> {
        self.world_ranks()
            .find(|&(ranked, _)| ranked == slot)
            .map(|(_, rank)| rank)
    }

    fn world_ranks(&self) -> impl Iterator<Item = (L::Slot, u16)> + '_ {
        (self.memos.of(Kinds::SOLVED).iter()).filter_map(|e| {
            if let Memo::WorldRank(rank) = e.memo {
                Some((e.slot, u16::from_le_bytes(rank)))
            } else {
                None
            }
        })
    }
}
