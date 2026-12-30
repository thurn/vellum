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

use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;

use super::super::super::limits::ExhaustUse;
use super::super::super::sources::Sources;
use super::super::each_units_payment;
use super::{Position, RichSupply, Search};

impl<L: Layout> Search<'_, L> {
    /// Whether a permanent that an outlet could still sacrifice or exile, untapped and not yet gone, has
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
            .filter(|o| o.removes_a_permanent())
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

    /// Adds to `out` each way the permanent in `slot` could add its own mana before it is
    /// sacrificed: a source's one tap, unless tapping it sacrifices it or its mana pays only a
    /// spell, or one activation of a mana ability the classes cannot say, its price paid from
    /// `pool`.
    pub(super) fn own_mana(
        &self,
        slot: L::Slot,
        pool: &RichSupply,
        restricted: &RichSupply,
        out: &mut Vec<(RichSupply, RichSupply)>,
    ) -> Result<(), Full> {
        if let Some(c) =
            (self.sources.classes().iter()).find(|c| !c.is_twin() && c.members.contains(slot))
        {
            if !c.is_consumed() && !c.is_restricted() {
                let mut p = *pool;
                p.add(c.kinds, c.amount.into());
                out.push((p, *restricted));
            }
            return Ok(());
        }
        let Some(extra) =
            (self.sources.extras.iter()).find(|e| !e.repeats && e.members.contains(slot))
        else {
            return Ok(());
        };
        for act in
            // An exhaust ability is left to the other sources where their order matters.
            (extra.activations.iter()).filter(|a| {
                !(a.consumed
                    || extra.bound && !a.takes().is_none()
                    || extra.ordered && a.exhaust != ExhaustUse::None)
            })
        {
            each_units_payment(pool, act.price, &mut |left| {
                act.each_units_split(&left, restricted, &mut |p, r| {
                    out.push((p, r));
                    Ok(true)
                })
            })?;
        }
        Ok(())
    }

    /// Applies any counter-removing mana ability without {T} on `slot` up to its counter count
    /// before `slot` is sacrificed. One with a mana price may also be left out, as its price
    /// may be needed elsewhere.
    pub(super) fn own_repeated_mana(
        &self,
        slot: L::Slot,
        starts: &mut Vec<(RichSupply, RichSupply)>,
    ) -> Result<(), Full> {
        for extra in self
            .sources
            .extras
            .iter()
            // Where life or energy is short, which activations take it is left to the other sources.
            .filter(|e| e.repeats && !e.bound && !e.ordered && e.members.contains(slot))
        {
            if extra.count == 0 {
                continue;
            }
            let count = u64::from(extra.count).min(self.cost.total(0).max(1));
            let mut next = Vec::new();
            for &(p, r) in starts.iter() {
                for act in extra.activations.iter().filter(|a| !a.consumed) {
                    if !act.price.is_zero() {
                        if !next.contains(&(p, r)) {
                            next.push((p, r));
                        }
                        let mut last = vec![(p, r)];
                        for _ in 0..count {
                            let mut more = Vec::new();
                            for (from, restricted) in &last {
                                each_units_payment(from, act.price, &mut |left| {
                                    act.each_units_split(&left, restricted, &mut |np, nr| {
                                        if !next.contains(&(np, nr)) {
                                            next.push((np, nr));
                                            more.push((np, nr));
                                        }
                                        Ok(true)
                                    })
                                })?;
                            }
                            last = more;
                        }
                        continue;
                    }
                    if act
                        .terms()
                        .iter()
                        .all(|t| t.kinds.is_power_of_two() || !t.uniform || t.amount.to_u64() <= 1)
                        && act.type_produced.is_zero()
                        && act.total_reserved() == 0
                    {
                        let mut p2 = p;
                        let mut r2 = r;
                        let dst = if act.restricted { &mut r2 } else { &mut p2 };
                        for t in act.terms() {
                            let n = i64::from(extra.count)
                                .checked_mul(t.amount.to_i64())
                                .ok_or(Full::here())?;
                            dst.add(t.kinds, n);
                        }
                        if !next.contains(&(p2, r2)) {
                            next.push((p2, r2));
                        }
                    } else {
                        let mut cur = vec![(p, r)];
                        for _ in 0..extra.count {
                            let mut step = Vec::new();
                            for (cp, cr) in &cur {
                                act.each_units_split(cp, cr, &mut |np, nr| {
                                    if !step.contains(&(np, nr)) {
                                        step.push((np, nr));
                                    }
                                    Ok(true)
                                })?;
                            }
                            cur = step;
                        }
                        for pair in cur {
                            if !next.contains(&pair) {
                                next.push(pair);
                            }
                        }
                    }
                }
            }
            if !next.is_empty() {
                *starts = next;
            }
        }
        Ok(())
    }
}
