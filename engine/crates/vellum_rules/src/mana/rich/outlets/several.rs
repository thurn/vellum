//! Outlets that tap several permanents at once, as "Tap two untapped creatures you control: Add
//! one mana of any color", in the search over outlets. Each activation taps them together (see
//! [CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
//! fully."
//!
//! Implements: none. Counts the mana of outlets that tap several permanents.
//!
//! [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183

use std::collections::BTreeSet;

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;

use super::{Position, RichSupply, Search};

/// `pool` with what an outlet adds.
pub(super) fn merge_supply(pool: &RichSupply, delta: &RichSupply) -> RichSupply {
    let mut p = *pool;
    for (kinds, n) in delta.nonempty() {
        p.add(kinds, n);
    }
    p
}

impl<L: Layout> Search<'_, L> {
    /// Whether the cost is paid after the outlet at `i`, whose cost taps several permanents,
    /// taps some of those it can take and what follows. A stack of interchangeable tokens counts for as
    /// many as it holds, and is all tapped once one of it is, so what is left of it is used no
    /// further.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tap_several(
        &self,
        i: usize,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
        pool: &RichSupply,
        restricted: &RichSupply,
        seen: &mut BTreeSet<Position<L>>,
    ) -> Result<bool, Full> {
        let o = &self.outlets[i];
        let able = o.fodder & !gone & !tapped;
        for taken in self.sets(able, o.takes.into()) {
            let mut next = tapped | taken;
            if o.taps_self {
                next.insert(o.slot);
            }
            for delta in &self.products[i].outcomes {
                let p = merge_supply(pool, delta);
                if self.dfs(gone, next, &p, restricted, seen)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// The sets of `able` that hold `n` permanents, each once: of permanents that lead to the
    /// same payment, the lowest go first ([`Search::takes`]).
    fn sets(&self, able: Bitboard<L::Slot>, n: u64) -> Vec<Bitboard<L::Slot>> {
        let mut found = BTreeSet::new();
        let mut open = vec![(Bitboard::EMPTY, n)];
        while let Some((taken, left)) = open.pop() {
            if left == 0 {
                found.insert(taken.sorted(|slot| slot));
                continue;
            }
            for slot in self.takes(able & !taken).sorted(|slot| slot) {
                let mut next = taken;
                next.insert(slot);
                let held = self.s.count_objects(Bitboard::single(slot));
                open.push((next, left.saturating_sub(held)));
            }
        }
        found
            .into_iter()
            .map(|slots| slots.into_iter().collect())
            .collect()
    }
}
