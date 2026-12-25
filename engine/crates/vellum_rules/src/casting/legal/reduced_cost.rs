//! Whether a card can be cast for its emerge or harmonize cost: whether some permanent it could
//! sacrifice or tap, or for harmonize none, leaves the reduced total cost payable.
//!
//! Implements: none. Checks the legality of emerge and harmonize for the priority options.
//!
//! The reduced-cost module (`casting::reduced`) owns emerge and harmonize (see CR 702.119 and
//! see CR 702.180). This check is kept apart so that the check of every other cast is
//! unchanged.

use crate::bitboard::Bitboard;
use crate::card::{Castings, Face, FaceIx, Filter, ManaCost};
use crate::decision::Refusal;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};
use vellum_kernel::layout::PaymentCost;

use super::super::costs::{From, fit_cost};
use super::super::for_objects::ForObjects;
use super::super::mana_payment;
use super::super::reduced::{self, Reduced};
use super::super::targets::{Itself, costs as target_costs, targetable};
use super::super::{any_mana, color_for_life, owed, target_life};
use super::payment::{pays_without_spending_mana, permitted};
use super::{Funds, OBJECT_PAYMENT_KEYWORDS, Situation, convoke, delve, mana};

/// Whether the caster can pay `cost` (with `base` before spell cost changes and `less` off it)
/// without spending any permanent in `kept`: via plain, restricted, or rich/priced mana
/// (`Funds::pays_for`), object-paying keywords, or Phyrexian life.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn pays_reduced<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    funds: &Funds<L>,
    (slot, face_index, face, costs): (L::Slot, FaceIx, &'static Face, Castings),
    (base, less): (ManaCost<u64>, u64),
    cost: PaymentCost<L>,
    x: u64,
    kept: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> bool {
    let pays_as_is = |cost: ForObjects<L>| {
        funds.pays_for(s, t, cost.by_mana(), kept, paying)
            || (t.can(Capability::PaysWithObjects)
                && (super::super::payment_keywords::of(s, t, now.player, slot, face)
                    .intersects(OBJECT_PAYMENT_KEYWORDS)
                    || face.waterbends())
                && ((delve::delves(s, t, now.player, slot, face)
                    && delve::delve_pays(
                        s, t, funds, now.player, slot, face_index, costs, cost, paying,
                    ))
                    || convoke::part_of(s, t, now.player, slot, face).is_some_and(|index| {
                        convoke::convoke_pays(s, t, funds, now.player, index, cost, paying)
                    })
                    || super::super::waterbend::card_pays(
                        s, t, funds, now.player, slot, face_index, face, costs, 0, cost, x, kept,
                        paying,
                    )))
    };
    // The permission the card is cast under may say which mana pays the cost.
    let pays_cost = |cost: PaymentCost<L>| {
        pays_as_is(ForObjects::as_printed(cost))
            || (t.can_either(Capability::AnyTypeMana, Capability::CastsExiled) && {
                let own = cost.paying_life(0);
                let permitted = permitted(s, t, now.player, slot, face_index, From::Priority, own);
                permitted.by_mana() != own && pays_as_is(permitted)
            })
    };
    if pays_cost(cost) {
        return true;
    }
    if t.can(Capability::Phyrexian) && cost.phyrexian() > 0 {
        return (1..=mana::life_symbols(s, t, now.player, cost.phyrexian())).any(|life| {
            now.reduce_spell_cost(s, t, slot, face, costs, x, base.paying_life(life), less)
                .and_then(fit_cost::<L>)
                .is_ok_and(pays_cost)
        });
    }
    false
}

/// What reduces the cost checked: the object emerge or harmonize takes, or the permanents of
/// a filter that may be sacrificed, each taking off the generic mana given.
#[derive(Clone, Copy)]
pub(super) enum Reduction {
    Object(Reduced),
    Sacrifices(Filter, u8),
}

/// Why the card in `slot` can't be cast as `face` for its emerge or harmonize cost `chosen`,
/// whose part takes the permanent to sacrifice or tap, with the total cost `base` before that
/// permanent's reduction (see CR 702.119a): "its total cost is reduced by an amount of generic
/// mana equal to the sacrificed creature's mana value." An emerge permanent's own mana counts,
/// since it may tap for mana before it is sacrificed (see CR 601.2g), except where a mana
/// ability would move it. A creature tapped for harmonize pays no mana. A spell that may
/// sacrifice permanents is checked the same way, however it is cast.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn refused<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    (slot, face_index, face, costs): (L::Slot, FaceIx, &'static Face, Castings),
    base: ManaCost<u64>,
    increase: u8,
    free: bool,
    x: u64,
    reduces: Reduction,
) -> Option<Refusal<L>> {
    let player = now.player;
    let paying = mana::Paying::casting(s, t, slot, face_index).for_costs(t, face, costs, free);
    let no_mana = t.can(Capability::CantSpendMana) && face.cant_spend_mana();
    let pays_left = |by: u64, mut kept: Bitboard<L::Slot>, cost: PaymentCost<L>, life: u16| {
        let paying = paying.owing(paying.owes().saturating_add(life));
        let cost = any_mana::left_as_paid(s, t, player, slot, face, cost);
        let pays = if no_mana {
            pays_without_spending_mana(
                s, t, now, slot, face_index, face, costs, cost, increase, false, x,
            )
        } else {
            let Some(funds) = now.funds(s, t) else {
                return Some(Refusal::Mana);
            };
            if t.can(Capability::HandMana) && funds.has_source(slot) {
                kept.insert(slot);
            }
            pays_reduced(
                s,
                t,
                now,
                funds,
                (slot, face_index, face, costs),
                (base, by),
                cost,
                x,
                kept,
                paying,
            )
        };
        if !pays {
            return Some(Refusal::Mana);
        }
        match mana_payment::whole_cost_payable(
            s,
            t,
            player,
            slot,
            face_index,
            face,
            costs,
            From::Priority,
            cost,
            kept,
            life,
            now.target_life.get(),
        ) {
            Ok(true) => None,
            Ok(false) => Some(Refusal::Cost),
            Err(_) => {
                now.probe.mark_incomplete();
                Some(Refusal::Cost)
            }
        }
    };
    let tries = |by: u64, kept: Bitboard<L::Slot>| {
        let cost = now.reduce_spell_cost(s, t, slot, face, costs, x, base, by);
        let Ok(cost) = cost.and_then(fit_cost::<L>) else {
            now.probe.mark_incomplete();
            return Some(Refusal::Mana);
        };
        let refusal = pays_left(by, kept, cost, 0);
        if refusal.is_none() || !color_for_life::possible(t) {
            return refusal;
        }
        let beside = owed::beside_cast(s, t, player, slot, face, costs, now.target_life.get());
        let cost = cost.paying_life(0);
        let pays = |cost, life| Ok(pays_left(by, kept, cost, life).is_none());
        match color_for_life::payable_so(s, t, player, cost, beside, pays) {
            Ok(true) => None,
            Ok(false) | Err(_) => refusal,
        }
    };
    let refusal = match reduces {
        Reduction::Object(chosen) => reduced::refusal(s, t, player, slot, chosen, tries),
        Reduction::Sacrifices(filter, less) => {
            reduced::sacrificing_refusal(s, t, player, slot, (filter, less), tries)
        }
    };
    if let Some(refusal) = refusal {
        return Some(refusal);
    }
    let ability = face.spell_ability_with(costs);
    let itself = Itself::casting(slot, face_index, costs);
    (TARGETS
        && (!targetable(s, t, ability, player, itself, 0, None)
            // Of what the targets add, only the life is asked here: the mana has the reduction of
            // a permanent not yet chosen.
            || (target_costs::priced(t)
                && !target_costs::some_payable(s, t, ability, face, player, itself, x, &mut |raise| {
                    Ok(raise.life == 0
                        || target_life::castable(s, t, player, slot, face, costs, raise.life, 0))
                })
                .unwrap_or(true))))
    .then_some(Refusal::Target)
}
