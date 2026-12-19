//! Mana for the price of a mana ability the search over outlets activates itself. A permanent
//! an outlet sacrifices may first activate its own mana ability, as a tapped creature with
//! "{2}, {Q}: Add one mana of any color" may before "Sacrifice a creature: Add one mana of any
//! color" takes it, and a permanent an
//! outlet tapped may untap with {Q} ([`super::untappers`]). The search pays such a price from
//! its pool, and the player's other sources are counted only once the outlets are done, so the
//! search taps one of them into the pool first. A mana ability's price is such a payment (see
//! [CR 605.3a]): "A player may activate an activated mana ability ... whenever they are casting
//! a spell or activating an ability that requires a mana payment".
//!
//! Implements: none. Counts mana for prices in the outlet payability search.
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a

use std::collections::BTreeSet;

use crate::bitboard::Bitboard;
use crate::card::CostAction;
use crate::fixed::Full;
use crate::layout::Layout;

use super::super::super::sources::Sources;
use super::{Position, RichSupply, Search};

impl<L: Layout> Search<'_, L> {
    /// Whether a permanent that an outlet could still sacrifice, untapped and not yet gone, has
    /// a mana ability of its own with a price that `pool` cannot cover yet. The search
    /// activates that ability before the outlet takes the permanent ([`Search::own_mana`]),
    /// paying the price from `pool` only. Comparing the price with the pool's size bounds how
    /// many other sources the search taps for it.
    pub(super) fn price_waits(
        &self,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
        pool: &RichSupply,
    ) -> bool {
        let fodder = (self.outlets.iter())
            .filter(|o| o.action == CostAction::Sacrifice)
            .fold(Bitboard::EMPTY, |all, o| all | o.fodder)
            & !gone
            & !tapped;
        if fodder.is_empty() {
            return false;
        }
        // A permanent in a class is tapped for that class's mana instead, as `own_mana` does.
        let classed = (self.sources.classes().iter())
            .filter(|c| !c.is_twin())
            .fold(Bitboard::EMPTY, |all, c| all | c.members);
        let have = pool.total();
        (self.sources.extras.iter())
            .filter(|e| !e.repeats && !(e.members & fodder & !classed).is_empty())
            .flat_map(|e| e.activations.iter())
            .any(|a| !a.consumed && a.price.total(0) > have)
    }

    /// Whether the cost is paid after one of the player's other sources is tapped for its mana
    /// into `pool`, so that a price can be paid from it: the first of each class, one no outlet
    /// could take where there is one, since the members of a class make the same mana. A source
    /// whose ability sacrifices it, as an Eldrazi Spawn's "Sacrifice this creature: Add {C}" or
    /// a Treasure's, is gone afterwards rather than tapped. Such sources were once left out, so
    /// a tapped Spawn and {C} in the pool could not pay the {2} of an Outlet Scarecrow that
    /// Springleaf Drum had tapped, and the check called a payment the rules allow unpayable.
    pub(super) fn tap_for_price(
        &self,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
        pool: &RichSupply,
        restricted: &RichSupply,
        seen: &mut BTreeSet<Position<L>>,
    ) -> Result<bool, Full> {
        let sources = Sources::of(
            self.s,
            self.t,
            self.player,
            self.exclude | gone | tapped | self.untappers.all,
            self.paying,
        )?;
        let fodder = (self.outlets.iter()).fold(Bitboard::EMPTY, |all, o| all | o.fodder);
        for c in sources.classes() {
            if c.is_twin() || c.is_restricted() || !(c.kinds.is_power_of_two() || c.amount == 1) {
                continue;
            }
            let Some(source) = (c.members & !fodder)
                .min(|slot| slot)
                .or_else(|| c.members.min(|slot| slot))
            else {
                continue;
            };
            let (mut next_gone, mut next_tapped) = (gone, tapped);
            if c.is_consumed() {
                next_gone.insert(source);
            } else {
                next_tapped.insert(source);
            }
            let mut p = *pool;
            p.add(c.kinds, c.amount.into());
            if self.dfs(next_gone, next_tapped, &p, restricted, seen)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
