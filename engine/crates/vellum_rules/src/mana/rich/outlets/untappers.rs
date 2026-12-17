//! Permanents with a mana ability whose cost is mana and {Q}, as Pili-Pala's "{2}, {Q}: Add
//! one mana of any color", in the search over outlets. An outlet that taps a chosen permanent,
//! as Springleaf Drum's "{T}, Tap an untapped creature you control", can tap one of these,
//! which may then untap for its own mana (see CR 107.6, the untap symbol, and see CR 605.3a). The
//! other sources read a permanent as it stands when the payment begins, untapped, so the
//! search activates the {Q} ability itself.
//!
//! A permanent that has untapped with {Q} is used no further, as a payment's plans activate
//! {Q} last, after every outlet: no outlet taps it again, which one could by the rules.
//!
//! Implements: none. Counts {Q} mana in the outlet payability search.

use std::collections::BTreeSet;

use crate::bitboard::Bitboard;
use crate::card::{CostAction, Keywords, ManaCost, ManaSet, Timing, Types};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{FaceFacts, GameTable, is_untap_with_mana_price};

use super::super::super::limits::used_up;
use super::super::super::sources::{Sources, abilities_if, allowed, controlled, has_untap_ability};
use super::{Outlet, Position, RichSupply, Search, each_units_payment};

/// One permanent's mana ability with {Q} and a mana price.
#[derive(Clone, Copy)]
pub(super) struct Untapper<L: Layout> {
    pub(super) slot: L::Slot,
    pub(super) price: ManaCost,
    pub(super) made: ManaSet,
}

/// The {Q} abilities the search activates itself, and their permanents as a set.
pub(super) struct Untappers<L: Layout> {
    pub(super) each: Vec<Untapper<L>>,
    pub(super) all: Bitboard<L::Slot>,
}

/// The mana abilities with {Q} and a mana price of `player`'s untapped permanents but
/// `exclude` that one of `outlets` could tap, where summoning sickness does not stop them.
pub(super) fn untappers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
    outlets: &[Outlet<L>],
) -> Untappers<L> {
    let mut out = Untappers {
        each: Vec::new(),
        all: Bitboard::EMPTY,
    };
    let tapped = (outlets.iter())
        .filter(|o| o.action == CostAction::Tap)
        .fold(Bitboard::EMPTY, |all, o| all | o.fodder);
    for (slot, d) in controlled(s, player) {
        if !tapped.contains(slot)
            || exclude.contains(slot)
            || !has_untap_ability(s, t, slot)
            || (d.types.intersects(Types::CREATURE)
                && s.object(slot).is_summoning_sick()
                && !d.keywords.contains(Keywords::HASTE))
        {
            continue;
        }
        for (ability, a) in abilities_if(s, t, slot, FaceFacts::has_mana_beyond_tap) {
            if !is_untap_with_mana_price(a)
                || a.timing() == Timing::AsInstant
                || a.spend().is_some()
                || used_up(s, slot, ability, a)
                || !allowed(s, t, slot, a, player, || s.ability_words(slot, ability))
            {
                continue;
            }
            out.each.push(Untapper {
                slot,
                price: a.cost().mana,
                made: a.produces(),
            });
            out.all.insert(slot);
        }
    }
    out
}

impl<L: Layout> Search<'_, L> {
    /// Whether the cost is paid after a permanent an outlet tapped untaps for its mana ability
    /// with {Q}, its price paid from `pool`, or after one of the other sources is tapped for
    /// its mana into `pool` so that such a price can be paid.
    pub(super) fn untap(
        &self,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
        pool: &RichSupply,
        restricted: &RichSupply,
        seen: &mut BTreeSet<Position<L>>,
    ) -> Result<bool, Full> {
        let waiting = |u: &&Untapper<L>| !gone.contains(u.slot) && tapped.contains(u.slot);
        if !self.untappers.each.iter().any(|u| waiting(&u)) {
            return Ok(false);
        }
        for u in self.untappers.each.iter().filter(waiting) {
            let mut used = gone;
            used.insert(u.slot);
            let mut found = false;
            each_units_payment(pool, u.price, &mut |left| {
                for p in Self::add_mana(u.made, &left) {
                    if self.dfs(used, tapped, &p, restricted, seen)? {
                        found = true;
                        return Ok(false);
                    }
                }
                Ok(true)
            })?;
            if found {
                return Ok(true);
            }
        }
        // The other sources are counted only once the outlets are done, so mana for the price
        // comes from tapping one of them now: the first of each class, one no outlet could
        // take where there is one, since the members of a class make the same mana.
        let sources = Sources::of(
            self.s,
            self.t,
            self.player,
            self.exclude | gone | tapped | self.untappers.all,
            self.paying,
        )?;
        let fodder = (self.outlets.iter()).fold(Bitboard::EMPTY, |all, o| all | o.fodder);
        for c in sources.classes() {
            if c.is_twin()
                || c.is_consumed()
                || c.is_restricted()
                || !(c.kinds.is_power_of_two() || c.amount == 1)
            {
                continue;
            }
            let Some(source) = (c.members & !fodder)
                .min(|slot| slot)
                .or_else(|| c.members.min(|slot| slot))
            else {
                continue;
            };
            let mut next_tapped = tapped;
            next_tapped.insert(source);
            let mut p = *pool;
            p.add(c.kinds, c.amount.into());
            if self.dfs(gone, next_tapped, &p, restricted, seen)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
