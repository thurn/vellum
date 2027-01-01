//! Whether a card can be cast for its emerge or harmonize cost or with offering: whether some
//! permanent it could sacrifice or tap, or for harmonize none, leaves the reduced total cost
//! payable.
//!
//! Implements: none. Checks the legality of those keywords for the priority options.
//!
//! The reduced-cost module (`casting::reduced`) owns emerge, harmonize and offering (see CR
//! 702.119, see CR 702.180 and see CR 702.48). This check is kept apart so that the check of every other cast is
//! unchanged.

use crate::bitboard::Bitboard;
use crate::card::{Castings, CostAction, Face, FaceIx, ManaCost};
use crate::continuous::rule_change::Less;
use crate::continuous::spell_cost::Raise;
use crate::decision::Refusal;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};
use vellum_kernel::layout::PaymentCost;

use super::super::any_number::{self, Gives};
use super::super::costs::{From, fit_cost};
use super::super::counters_for_less;
use super::super::for_objects::ForObjects;
use super::super::mana_payment;
use super::super::parts;
use super::super::reduced::{self, Both, Reduced};
use super::super::targets::{Itself, costs as target_costs, targetable, x as by_x};
use super::super::{any_mana, color_for_life, life_for_less, owed};
use super::payment::{pays_without_spending_mana, permitted};
use super::{Funds, OBJECT_PAYMENT_KEYWORDS, Situation, convoke, delve, higher_x, mana};

/// Whether the caster can pay `cost` (with `base` before spell cost changes and `less` off it)
/// without spending any permanent in `kept`, of which the cost taps those in `tapped`: via plain, restricted, or rich/priced mana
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
    (base, less): (ManaCost<u64>, Less),
    cost: PaymentCost<L>,
    x: u64,
    kept: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
    tapped: Bitboard<L::Slot>,
) -> bool {
    let pays_as_is = |cost: ForObjects<L>| {
        let paying = cost.paying(t, paying);
        funds.pays_for(
            s,
            t,
            cost.by_mana(s, t, now.player, || paying),
            kept,
            paying,
        ) || (t.can(Capability::PaysWithObjects)
            && (super::super::payment_keywords::of(s, t, now.player, slot, face)
                .intersects(OBJECT_PAYMENT_KEYWORDS)
                || face.waterbends())
            && ((delve::delves(s, t, now.player, slot, face)
                && delve::delve_pays(
                    s,
                    t,
                    funds,
                    now.player,
                    slot,
                    face_index,
                    costs,
                    cost,
                    paying,
                    tapped,
                    convoke::Rest::holding(kept),
                ))
                || convoke::part_of(s, t, now.player, slot, face).is_some_and(|index| {
                    let rest = convoke::Rest::holding(kept);
                    convoke::convoke_pays(
                        s, t, funds, now.player, index, cost, paying, tapped, rest,
                    )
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
                let once = now.once.get();
                let permitted = permitted(
                    s,
                    t,
                    now.player,
                    slot,
                    face_index,
                    From::Priority,
                    own,
                    once,
                );
                (permitted.by_mana(s, t, now.player, || paying) != own || permitted.is_noted())
                    && pays_as_is(permitted)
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

/// What reduces the cost checked: the object emerge, harmonize or offering takes, the two that a
/// given emerge and offering take together, the objects its caster may give up any number of, or
/// the counters they may remove.
#[derive(Clone, Copy)]
pub(super) enum Reduction {
    Object(Reduced),
    Both(Both),
    AnyNumber(Gives),
    /// Nothing but the counters its caster may remove ([`counters_for_less`]), which take mana off
    /// beside any of the others too.
    Counters,
}

impl Reduction {
    /// What reduces the cost of casting `face` of the card in `slot` with `costs`, if anything that
    /// its caster gives up does.
    pub(super) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: &'static Face,
        costs: Castings,
    ) -> Option<Reduction> {
        reduced::both(face, costs)
            .map(Reduction::Both)
            .or_else(|| reduced::reduced(face, costs).map(Reduction::Object))
            .or_else(|| {
                any_number::gives(s, t, player, slot, face, costs).map(Reduction::AnyNumber)
            })
            .or_else(|| counters_for_less::each(face).map(|_| Reduction::Counters))
    }

    /// Whether the cost taps what reduces it.
    fn taps(self) -> bool {
        let action = match self {
            Reduction::Object((keyword, _)) | Reduction::Both([(keyword, _), _]) => {
                keyword.action()
            }
            Reduction::AnyNumber(gives) => gives.what.action,
            Reduction::Counters => return false,
        };
        matches!(action, CostAction::Tap)
    }
}

/// Why the card in `slot` can't be cast as `face` for its emerge, harmonize or offering cost `chosen`,
/// whose part takes the permanent to sacrifice or tap, with the total cost `base` before that
/// permanent's reduction (see CR 702.119a): "its total cost is reduced by an amount of generic
/// mana equal to the sacrificed creature's mana value." An emerge permanent's own mana counts,
/// since it may tap for mana before it is sacrificed (see CR 601.2g), except where a mana
/// ability would move it. A creature tapped for harmonize pays no mana. A spell whose
/// caster may give up any number of objects is checked the same way, however it is cast. `base` says the
/// cost with an X, of which `least` is the least that may be announced: X is announced first, so
/// each X that its targets allow is tried.
#[cold]
#[inline(never)]
#[allow(
    clippy::too_many_arguments,
    reason = "each check of the cost reads the closures before it"
)]
pub(super) fn refused<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    (slot, face_index, face, costs, itself): (L::Slot, FaceIx, &'static Face, Castings, Itself<L>),
    base: &dyn Fn(u64) -> ManaCost<u64>,
    increase: u8,
    from: From,
    least: Option<u8>,
    reduces: Reduction,
) -> Option<Refusal<L>> {
    let (player, free) = (now.player, from.free());
    // The counters that the number being tried removes, which the mana must leave.
    let counters = std::cell::Cell::new(0);
    let paying = mana::Paying::casting(s, t, slot, face_index)
        .cast_by(s, t, player)
        .for_costs(t, face, costs, free);
    let no_mana = t.can(Capability::CantSpendMana) && face.cant_spend_mana();
    let pays_left = |(x, base): (u64, ManaCost<u64>),
                     by: Less,
                     mut kept: Bitboard<L::Slot>,
                     cost: PaymentCost<L>,
                     life: u16,
                     choice| {
        let paying = paying
            .owing(paying.owes().saturating_add(life))
            .or_colorless(t, &cost);
        let cost = any_mana::left_as_paid(s, t, player, slot, face, cost, now.once.get());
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
                if reduces.taps() {
                    kept
                } else {
                    Bitboard::EMPTY
                },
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
            choice,
            life,
            now.target_life.get(),
            counters.get(),
            now.once.get(),
        ) {
            Ok(true) => None,
            Ok(false) => Some(Refusal::Cost),
            Err(_) => {
                now.probe.mark_incomplete();
                Some(Refusal::Cost)
            }
        }
    };
    let try_choice =
        |(x, base): (u64, ManaCost<u64>), by: Less, kept: Bitboard<L::Slot>, choice| {
            let cost = now.reduce_spell_cost(s, t, slot, face, costs, x, base, by);
            let Ok(cost) = cost.and_then(fit_cost::<L>) else {
                now.probe.mark_incomplete();
                return Some(Refusal::Mana);
            };
            let refusal = pays_left((x, base), by, kept, cost, 0, choice);
            if refusal.is_none() || !color_for_life::possible(t) {
                return refusal;
            }
            let beside = owed::beside_cast(s, t, player, slot, face, costs, now.target_life.get());
            let payable = life_for_less::offers(s, t, player, slot, face).any_before_changes(
                s,
                t,
                player,
                slot,
                (face, costs, x),
                base,
                &by,
                &mut |left, less| {
                    let (base, by) = (left.base, left.less(by).unwrap_or(by));
                    let paid = 2 * u16::from(less);
                    let beside = beside + u64::from(paid);
                    if less > 0 && !life_for_less::has_life(s, t, player, beside) {
                        return Ok(false);
                    }
                    let cost = now.reduce_spell_cost(s, t, slot, face, costs, x, base, by)?;
                    let cost = fit_cost::<L>(cost)?.paying_life(0);
                    let pays = |cost, life: u16| {
                        let life = life.saturating_add(paid);
                        Ok(pays_left((x, base), by, kept, cost, life, choice).is_none())
                    };
                    color_for_life::payable_to_cast(s, t, player, cost, beside, pays)
                },
            );
            match payable {
                Ok(true) => None,
                Ok(false) | Err(_) => refusal,
            }
        };
    // Why the cost with this X can't be paid, with what the targets being tried add to it.
    let refusal_at = |x: u64, raise: Raise| {
        let base = target_costs::raised(base(x), raise.mana.max(0));
        let less = raise.mana.min(0).unsigned_abs();
        let tries = |by: Less, kept| {
            super::super::cost_choice::spell_refusal(
                s,
                t,
                player,
                slot,
                (face, costs),
                base,
                x,
                raise.life,
                &|base, choice| try_choice((x, base), by.and(less), kept, choice),
            )
        };
        now.target_life.set(raise.life);
        // `off` is what the counters removed take off beside the object chosen.
        let refused = |off: u64| {
            let tries = |by: Less, kept| tries(by.and(off), kept);
            match reduces {
                Reduction::Object(chosen) => reduced::refusal(s, t, player, slot, chosen, tries),
                Reduction::Both(both) => reduced::refusal_of_both(s, t, player, slot, both, tries),
                Reduction::AnyNumber(gives) => {
                    reduced::giving_refusal(s, t, player, slot, gives, tries)
                }
                Reduction::Counters => tries(Less::NONE, Bitboard::EMPTY),
            }
        };
        let refusal = if let Some(each) = counters_for_less::each(face) {
            let most = parts::squad::most_counters(s, t, player, slot, face, costs);
            counters_for_less::refusal(each, most, &|off, count| {
                counters.set(count);
                refused(off)
            })
        } else {
            refused(0)
        };
        now.target_life.set(0);
        refusal
    };
    let after = now.for_targets(s, t, slot, face, costs);
    let s = after.as_deref().unwrap_or(s);
    let ability = face.spell_ability_with(costs);
    if TARGETS
        && let Some(least) = least
        && t.can(Capability::XTargets)
        && let cast = (slot, face_index, face, costs, increase)
        && let Some(refusal) =
            by_x::refusal(s, t, player, cast, least, &now.probe, &mut { refusal_at })
    {
        return refusal;
    }
    let x = u64::from(least.unwrap_or(0));
    // A spell that costs less for some targets may be payable with those alone, which the check
    // of its targets below finds.
    let may_fall = TARGETS && target_costs::priced(t) && target_costs::may_fall(t, ability);
    if !may_fall && let Some(refusal) = refusal_at(x, Raise::NONE) {
        return Some(refusal);
    }
    let itself = itself.announcing(x);
    let mut payable = |raise: Raise| {
        let checked = !may_fall && raise.mana == 0 && raise.life == 0;
        Ok(checked || refusal_at(x, raise).is_none())
    };
    if !TARGETS
        || targetable(s, t, ability, player, itself, 0, None)
            && (!target_costs::priced(t)
                || target_costs::some_payable(s, t, ability, face, player, itself, x, &mut payable)
                    .unwrap_or(true))
    {
        return None;
    }
    let way = (slot, face, costs, from);
    higher_x::refusal(s, t, player, way, itself, least, &now.probe, &mut {
        refusal_at
    })
}
