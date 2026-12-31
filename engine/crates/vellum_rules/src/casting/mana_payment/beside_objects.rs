//! What delve, convoke and improvise leave a spell to pay its other costs with. A creature tapped for
//! convoke can still be sacrificed, and so can a land tapped for mana, but a Treasure that sacrifices
//! itself for mana can't.
//!
//! Implements: none. The module above keeps the resources for a spell's other costs.

use std::cell::Cell;

use super::super::for_objects::ForObjects;
use super::super::legal::OBJECT_PAYMENT_KEYWORDS;
use super::super::outlets::{self, simulate};
use super::super::{convoke, delve, parts, payment_keywords};
use super::PermanentCost;
use crate::bitboard::Bitboard;
use crate::card::FaceIx;
use crate::engine::collapse;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::mana::{self, Funds, Paying};
use crate::replacement::event::{self, Entry, Reason, Sink};
use crate::state::{Casting, StackEntry, State, Zone};
use crate::table::GameTable;
use crate::zones::tokens::stack::split_one;
use vellum_kernel::UnsignedNumber as _;

/// Whether objects and mana pay the mana of a spell in this state, with these funds and with no mana
/// from this set of sources, which may still be tapped for convoke or improvise.
pub(in crate::casting) type Pays<'a, L> =
    &'a dyn Fn(&State<L>, &Funds<L>, Bitboard<<L as Layout>::Slot>) -> bool;

/// The most sets of sources [`PermanentCost::leaves_rest`] tries to leave out of the mana. Past
/// these, it says no to a cost a payment could make, never yes to one it cannot.
const TRIES: u32 = 64;

/// The most sources in such a set.
const MOST_SPARED: usize = 8;

impl<L: Layout> PermanentCost<L> {
    /// The other parts of the spell `entry` that `c` casts, if a mana ability could take what they
    /// need: `None` where every payment of its mana with none of `exclude` leaves them payable.
    pub(in crate::casting) fn contested(
        s: &State<L>,
        t: &GameTable,
        c: &Casting<L>,
        entry: &StackEntry<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
    ) -> Result<Option<Self>, Full> {
        let Some(other) = Self::of_entry(s, t, entry, c.cost_choice()) else {
            return Ok(None);
        };
        let contested = outlets::offered(s, t, c.player)
            || !mana::used_up(s, t, c.player, exclude, paying)?.is_empty();
        Ok(contested.then(|| other.with_squad(c.replicates.to_u64())))
    }

    /// Whether the spell can be paid for with its delve, convoke or improvise beside its other
    /// parts. The permanents that a part taps are kept for it ([`parts::kept`]), so no mana ability
    /// and no convoke takes one, nor any in `exclude`. A player with an outlet, which could take
    /// one of those kept, is not offered it.
    #[cold]
    #[inline(never)]
    pub(super) fn payable_with_objects(
        &self,
        s: &State<L>,
        t: &GameTable,
        face_index: FaceIx,
        mana: ForObjects<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
    ) -> Result<bool, Full> {
        let (player, slot, face, costs) = (self.player, self.slot, self.face, self.costs);
        if !payment_keywords::of(s, t, player, slot, face).intersects(OBJECT_PAYMENT_KEYWORDS) {
            return Ok(false);
        }
        let taps = !parts::kept::reserved(s, t, player, slot, face, costs).is_empty();
        if (taps && outlets::offered(s, t, player)) || !self.rest_is_payable(s, t)? {
            return Ok(false);
        }
        // The tokens kept are parted from a stack of more of them as the spell is cast.
        let parted;
        let s = if taps {
            let mut apart = s.clone();
            parts::kept::set_apart(&mut apart, t, &mut Sink::off(), player, slot, face, costs)?;
            parted = apart;
            &parted
        } else {
            s
        };
        let kept = parts::kept::reserved(s, t, player, slot, face, costs) | exclude;
        let funds = Funds::of(s, t, player)?;
        let rest = convoke::Rest {
            held: Bitboard::EMPTY,
            other: Some(self),
        };
        if delve::delves(s, t, player, slot, face) {
            return Ok(delve::delve_pays(
                s, t, &funds, player, slot, face_index, costs, mana, paying, kept, rest,
            ));
        }
        Ok(
            convoke::part_of(s, t, player, slot, face).is_some_and(|index| {
                convoke::convoke_pays(s, t, &funds, player, index, mana, paying, kept, rest)
            }),
        )
    }

    /// Whether the counters that lower the cost of a spell with delve, convoke or improvise are left
    /// to pay it, where the caller has found that those keywords cover its mana. What they spend
    /// keeps its counters, so the spell is offered where the counters that no mana ability could take
    /// are enough.
    #[cold]
    #[inline(never)]
    pub(super) fn keeps_counters_beside_objects(
        &self,
        s: &State<L>,
        t: &GameTable,
    ) -> Result<bool, Full> {
        let (player, slot, face, costs) = (self.player, self.slot, self.face, self.costs);
        Ok(
            payment_keywords::of(s, t, player, slot, face).intersects(OBJECT_PAYMENT_KEYWORDS)
                && !outlets::offered(s, t, player)
                && parts::squad::counters_mana_leaves(s, t, player, slot, face, costs)
                    >= self.squad_times
                && self.rest_is_payable(s, t)?,
        )
    }

    /// Whether `pays` says that objects and mana can pay `cost`, the mana of the spell or what is
    /// left of it, with every other part of its cost payable after. No mana comes from `exclude`,
    /// as `pays` knows. `funds` are those of `s`.
    ///
    /// A source that its mana ability uses up is the only thing such a payment takes from the other
    /// parts. So where these can't be paid with all of those sources gone, `pays` is asked again
    /// with some of them making no mana.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::casting) fn leaves_rest(
        &self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
        cost: ForObjects<L>,
        pays: Pays<'_, L>,
    ) -> Result<bool, Full> {
        if !pays(s, funds, Bitboard::EMPTY) || !self.rest_is_payable(s, t)? {
            return Ok(false);
        }
        let used_up = mana::used_up(s, t, self.player, exclude, paying)?;
        if used_up.is_empty() || self.rest_is_payable_without(s, t, used_up)? {
            return Ok(true);
        }
        let tries = Cell::new(TRIES);
        for most in 1..=MOST_SPARED {
            if self.pays_sparing(
                s,
                t,
                (used_up, used_up),
                Bitboard::EMPTY,
                most,
                &tries,
                pays,
            )? {
                return Ok(true);
            }
            if tries.get() == 0 {
                break;
            }
        }
        // A source that can also make mana without being used up is spared whole above.
        let by_mana = cost.by_mana(s, t, self.player, || paying);
        self.payable(s, t, by_mana, exclude, paying)
    }

    /// Whether the mana can be paid with `spared` and `most` more of `candidates` making none of it,
    /// so that the other parts are payable though the rest of `used_up` is gone.
    #[allow(clippy::too_many_arguments)]
    fn pays_sparing(
        &self,
        s: &State<L>,
        t: &GameTable,
        (used_up, mut candidates): (Bitboard<L::Slot>, Bitboard<L::Slot>),
        spared: Bitboard<L::Slot>,
        most: usize,
        tries: &Cell<u32>,
        pays: Pays<'_, L>,
    ) -> Result<bool, Full> {
        // Interchangeable sources are one candidate, and one token is parted from its stack.
        for slot in collapse(s, candidates).one_per_stack().sorted(|slot| slot) {
            if tries.get() == 0 {
                return Ok(false);
            }
            tries.set(tries.get() - 1);
            let mut one = slot;
            let parted;
            let state = if s.has_stacks() && s.multiplicity(slot) > 1 {
                parted = simulate(s, t, |after, sink| {
                    one = split_one(after, sink, slot)?;
                    Ok(())
                })?;
                &parted
            } else {
                s
            };
            let spared = spared | Bitboard::single(one);
            let used_up = used_up & !Bitboard::single(one);
            if pays(state, &Funds::of(state, t, self.player)?, spared) {
                let found = if most > 1 {
                    let left = (used_up, candidates & !Bitboard::single(one));
                    self.pays_sparing(state, t, left, spared, most - 1, tries, pays)?
                } else {
                    self.rest_is_payable_without(state, t, used_up)?
                };
                if found {
                    return Ok(true);
                }
            }
            candidates.remove(slot);
        }
        Ok(false)
    }

    /// Whether every other part of the cost can be paid once mana abilities have used up `gone`.
    fn rest_is_payable_without(
        &self,
        s: &State<L>,
        t: &GameTable,
        gone: Bitboard<L::Slot>,
    ) -> Result<bool, Full> {
        let after = simulate(s, t, |after, sink| {
            let permanents = gone & after.in_zone(Zone::Battlefield);
            for (gone, to, reason) in [
                (permanents, Zone::Graveyard, Reason::Sacrifice),
                (gone & !permanents, Zone::Exile, Reason::Exile),
            ] {
                event::move_batch(after, t, sink, gone, to, reason, Entry::default())?;
            }
            Ok(())
        })?;
        self.rest_is_payable(&after, t)
    }
}
