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
use crate::card::{CostAction, ManaCost, ManaSet};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{FaceFacts, GameTable, is_untap_with_mana_price};

use super::super::super::limits::used_up;
use super::super::super::sources::{abilities_if, allowed, controlled, has_untap_ability};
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
    let locked = super::super::super::sources::locked(s, t, player);
    for (slot, d) in controlled(s, player) {
        if !tapped.contains(slot)
            || exclude.contains(slot)
            || locked.stops(slot, d)
            || !has_untap_ability(s, t, slot)
            || crate::continuous::rule_change::too_new_to_tap(s, t, slot, d)
        {
            continue;
        }
        for (ability, a) in abilities_if(s, t, slot, FaceFacts::has_mana_beyond_tap) {
            if !is_untap_with_mana_price(a)
                || a.timing().needs_priority()
                || a.spend().is_some()
                || used_up(s, t, slot, ability, a)
                || !allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
            {
                continue;
            }
            let spends = crate::continuous::rule_change::spends_to_activate(s, t, player, slot);
            let made = a.produces();
            let made = vellum_card::ManaSet {
                colors: crate::mana::recolored_kinds(s, t, player, made.colors),
                ..made
            };
            let prices = spends.ways(spends.matched(a.cost().mana));
            (out.each).extend(prices.map(|price| Untapper { slot, price, made }));
            out.all.insert(slot);
        }
    }
    out
}

impl<L: Layout> Search<'_, L> {
    /// Whether the cost is paid after a permanent an outlet tapped untaps for its mana ability
    /// with {Q}, its price paid from `pool`, or after one of the other sources is tapped for
    /// its mana into `pool` so that such a price, or the price of the own mana ability of a
    /// permanent an outlet could sacrifice ([`Search::price_waits`]), can be paid.
    pub(super) fn untap(
        &self,
        gone: Bitboard<L::Slot>,
        tapped: Bitboard<L::Slot>,
        pool: &RichSupply,
        restricted: &RichSupply,
        seen: &mut BTreeSet<Position<L>>,
    ) -> Result<bool, Full> {
        let waiting = |u: &&Untapper<L>| !gone.contains(u.slot) && tapped.contains(u.slot);
        let untapping = self.untappers.each.iter().any(|u| waiting(&u));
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
        if !untapping && !self.price_waits(gone, tapped, pool) {
            return Ok(false);
        }
        self.tap_for_price(gone, tapped, pool, restricted, seen)
    }
}
