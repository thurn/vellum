//! Manual payment helpers for priced and multi-term mana abilities.
//!
//! Implements: none. Supports `mana::manual::manual_options` and `manual_pay` in rich mana games.

use vellum_card::mana::SymbolCount;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost, ObjectAbility};
use crate::decision::OPTIONS;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Table};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::super::manual::ManualOption;

use super::super::pool::{helps, pay_unit_keeping, payable};
use super::super::remembered::Paying;
use super::super::sources::Sources;
use super::super::{KINDS, Taps};
use super::{
    RichActivation, RichSupply, activate_extra_step, each_pool_payment, pays_from_state,
    pays_from_state_with,
};

fn remembered_by_kind<L: Layout>(s: &State<L>, player: Seat) -> [u64; KINDS] {
    let mut held = [0u64; KINDS];
    for entry in s.player(player).remembered_mana() {
        held[entry.color.index()] += 1;
    }
    held
}

/// Offers priced and multi-term mana abilities whose price is payable from the pool and, if
/// `filtered`, that leave `remaining` payable afterwards.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::mana) fn manual_extra_options<
    L: Layout,
    N: vellum_kernel::UnsignedNumber,
    S: SymbolCount,
>(
    s: &State<L>,
    player: Seat,
    remaining: ManaCost<N, S>,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    filtered: bool,
    out: &mut L::Queue<ManualOption<L>, OPTIONS>,
) -> Result<(), Full> {
    let restricted_pool = remembered_by_kind(s, player);
    for (ei, extra) in sources.extras.iter().enumerate() {
        // Mana that already pays the rest is only exchanged for other mana to no end.
        if filtered
            && (super::unlimited::exchanges(extra) || extra.is_paid_life())
            && super::super::amounts_pay(pool, remaining)
        {
            continue;
        }
        // Nor is life paid for more of its mana than the cost and the prices of the others could take.
        // Floating mana of another kind may pay for none of what is left.
        if filtered
            && extra.is_paid_life()
            && (extra.activations.iter()).all(|act| {
                pool[act.paid_color().index()].to_u64()
                    >= super::unlimited::counts(&sources.extras, remaining)[ei].into()
            })
        {
            continue;
        }
        let mut extra_used: Taps<L> = Table::filled(0);
        extra_used[ei] = 1;
        // Of the abilities of several basic land types whose mana is replaced alike, the first alone.
        let mut replaced = 0u8;
        // Each option is activated now, so none is offered for the price of a later one.
        for act in (extra.activations.iter()).filter(|act| sources.firsts.allows(act.first)) {
            let after = sources.after(act.takes(), act.exhaust, act.first);
            let sources = after.as_ref().unwrap_or(sources);
            let mut ok = !filtered && super::super::amounts_pay(pool, act.price);
            each_pool_payment(pool, act.price, &mut |_, pool_after_price| {
                if ok {
                    return Ok(false);
                }
                act.each_made_split(&mut |made, restricted_made| {
                    let made = act.doubled_made(pool_after_price, restricted_pool, made)?;
                    let mut after = pool_after_price;
                    for (a, &m) in after.iter_mut().zip(&made) {
                        *a = a.checked_add(m).ok_or(Full::here())?;
                    }
                    ok = pays_after(act, sources, after, restricted_made, &extra_used, remaining)?;
                    Ok(!ok)
                })
            })?;
            if !ok {
                continue;
            }
            if act.ability.is_none() && act.replacement.is_some_and(|(_, p)| p.hides_own_kinds()) {
                if replaced & !act.original_kind != 0 {
                    continue;
                }
                replaced |= act.original_kind;
            }
            let option = if extra.is_paid_life() {
                ManualOption::PayLife {
                    life: u8::try_from(act.toll.life).expect("a rule's life fits in a byte"),
                    color: act.paid_color(),
                }
            } else if let Some(ability) = act.ability {
                ManualOption::Activate {
                    slot: member(extra),
                    ability,
                }
            } else {
                let kind = act.original_kind.trailing_zeros() as usize;
                ManualOption::Mana {
                    slot: member(extra),
                    color: ManaColor::ALL[kind],
                }
            };
            if !out.as_slice().contains(&option) {
                out.push(option)?;
            }
        }
    }
    Ok(())
}

/// The permanent or card that an option of `extra` names.
fn member<L: Layout>(extra: &super::Extra<L>) -> L::Slot {
    extra.members.min(|s| s).expect("an extra has a member")
}

/// Whether `remaining` can be paid once `act` was activated: from `pool`, the restricted mana
/// `made` that `act` made, and the sources not in `extra_used`.
fn pays_after<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    act: &RichActivation<L::Mana>,
    sources: &Sources<L>,
    pool: [L::Mana; KINDS],
    made: [L::Mana; KINDS],
    extra_used: &Taps<L>,
    remaining: ManaCost<N, S>,
) -> Result<bool, Full> {
    let taps = Table::filled(0);
    if act.colored {
        if remaining.has_other_ways() {
            return super::super::monocolored::any(remaining, &mut |cost| {
                pays_after(act, sources, pool, made, extra_used, cost)
            });
        }
        let made = made.map(vellum_kernel::UnsignedNumber::to_u64);
        // Mana that pays no symbol is made to no end.
        if !(0..KINDS).any(|k| made[k] > 0 && super::super::colored::helps(remaining, k)) {
            return Ok(false);
        }
        return super::super::colored::covers(remaining, made, &mut |rest, _| {
            let spare = &RichSupply::NONE;
            pays_from_state_with(pool, sources, &taps, 0, extra_used, None, rest, spare)
        });
    }
    let mut spare = RichSupply::NONE;
    for (k, &n) in made.iter().enumerate() {
        if !n.is_zero() {
            spare.add(1 << k, n.to_i64());
        }
    }
    pays_from_state_with(pool, sources, &taps, 0, extra_used, None, remaining, &spare)
}

/// Whether spending one unit of `color` toward `remaining` after tapping a source leaves the rest
/// of `remaining` payable.
#[cold]
#[inline(never)]
pub(in crate::mana) fn manual_can_spend_after<
    L: Layout,
    N: vellum_kernel::UnsignedNumber,
    S: SymbolCount,
>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    color: ManaColor,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    if !helps(remaining, color.index()) {
        return Ok(false);
    }
    let sources = Sources::of(s, t, player, exclude, paying)?;
    let mut pool = sources.pool(s, player);
    if pool[color.index()].is_zero() {
        return Ok(true);
    }
    pool[color.index()] -= L::Mana::ONE;
    let keeps = |rest: ManaCost<N, S>| -> Result<bool, Full> {
        Ok(sources.units(pool, &Table::filled(0)).pays(rest)
            || pays_from_state(
                pool,
                &sources,
                &Table::filled(0),
                0,
                &Table::filled(0),
                rest,
            )?)
    };
    let mut rest = remaining;
    let paid = pay_unit_keeping(&mut rest, color.index(), &mut { keeps })?;
    debug_assert!(paid, "the unit helps, so it pays part of the cost");
    keeps(rest)
}

/// Whether an effect may replace the mana of `color` that the ability of a basic land type of the
/// permanent in `slot` makes (see CR 305.6), or adds restricted mana to it that `paying` accepts, so
/// that the planner of priced abilities taps it for that.
#[cold]
#[inline(never)]
pub(in crate::mana) fn replaces_intrinsic<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    color: ManaColor,
    paying: &Paying<L>,
) -> Result<bool, Full> {
    Ok(t.can(Capability::ManaChanges)
        && s.has_mana_changes()
        && s.object(slot).on_battlefield()
        && s.intrinsic_mana(t, slot) & (1 << color.index()) != 0
        && super::super::changes::is_replaced_or_reserved(s, t, slot, paying)?)
}

/// Performs an offered `Opt::Activate` of a priced or multi-term mana ability: pays its price
/// from the pool in a way that leaves `remaining` payable, taps its source and adds its mana. Or the
/// `Opt::Mana` of a basic land type's kind (`Err`) where an effect may replace what it makes
/// ([`replaces_intrinsic`]).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::mana) fn manual_pay_extra<
    L: Layout,
    N: vellum_kernel::UnsignedNumber,
    S: SymbolCount,
>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: ManaCost<N, S>,
    slot: L::Slot,
    tapped_for: Result<ObjectAbility, ManaColor>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<(ManaCost<N, S>, Option<ManaColor>), Full> {
    let ability = tapped_for.ok();
    let is_it = |act: &RichActivation<L::Mana>| match tapped_for {
        Ok(ability) => act.ability == Some(ability),
        Err(color) => act.ability.is_none() && act.original_kind == 1 << color.index(),
    };
    let sources = Sources::of(s, t, player, exclude, paying)?;
    let pool = sources.pool(s, player);
    let (ei, extra) = sources
        .extras
        .iter()
        .enumerate()
        .find(|(_, extra)| {
            extra.members.contains(slot)
                && (extra.activations.iter()).any(|a| is_it(a) && sources.firsts.allows(a.first))
        })
        .expect("an offered extra mana source");
    // One price may be planned as several, for each way that mana of one color pays it, and the pool
    // need not pay each.
    let of_ability = (extra.activations.iter()).filter(|a| {
        is_it(a) && sources.firsts.allows(a.first) && super::super::amounts_pay(pool, a.price)
    });
    let extra_used = one_of::<L>(ei);
    let payment = |s: &State<L>, act: &super::RichActivation<L::Mana>| {
        if paying.asks_source(&remaining) {
            return payment_by_source((s, t, player, slot), act, pool, remaining, exclude, paying);
        }
        payment_after_activation(s, player, act, pool, &sources, &extra_used, remaining)
    };
    // The player picks the cards an activation reveals, or says how many counters it removes, at
    // least as many as leave the rest payable.
    let mut number = 0;
    if let Some(ability) = ability
        && of_ability.clone().any(|a| a.number > 0)
    {
        let mut least = None;
        for act in of_ability.clone() {
            if least.is_none_or(|n| act.number < n) && payment(s, act)?.0 {
                least = Some(act.number);
            }
        }
        let least = least.unwrap_or(1);
        number = if let Some(kind) = removal_of(s, t, slot, ability) {
            // The planner counts no more than a byte holds, and `least` is among its numbers.
            let n = super::super::counted::ask(s, sink, player, slot, kind, least.into())?;
            u8::try_from(vellum_kernel::UnsignedNumber::to_u64(n)).map_err(|_| Full::here())?
        } else {
            super::super::reveal::reveal_picked(s, t, sink, player, slot, ability, least)?
        };
    }
    // The payment announces the least X that leaves the rest payable.
    let mut x = None;
    for act in of_ability.clone() {
        if act.x > 0 && x.is_none_or(|n| act.x < n) && payment(s, act)?.0 {
            x = Some(act.x);
        }
    }
    let x = x
        .or_else(|| of_ability.clone().map(|a| a.x).min())
        .unwrap_or(0);
    // A devotion term is planned once for each color, so its player says which (see CR 106.4).
    let color = if s
        .abilities(t, slot)
        .any(|(id, a)| Some(id) == ability && super::super::devotion::is_one_color(a))
    {
        let (mut all, mut paying) = (0, 0);
        for act in of_ability
            .clone()
            .filter(|a| a.number == number && a.x == x)
        {
            all |= act.original_kind;
            if payment(s, act)?.0 {
                paying |= act.original_kind;
            }
        }
        let offered = if paying == 0 { all } else { paying };
        Some(super::super::devotion::ask(
            s, t, sink, player, slot, offered,
        )?)
    } else {
        None
    };
    // A term of different colors is planned once for each set of them, so its player says them
    // one at a time.
    let colors = if s.abilities(t, slot).any(|(id, a)| {
        Some(id) == ability
            && (a.product().iter()).any(|term| term.kinds == vellum_card::Kinds::DifferentColors)
    }) {
        let (mut all, mut paying) = (Vec::new(), Vec::new());
        for act in of_ability.clone().filter(|act| act.replacement.is_none()) {
            all.push(made_by_own_terms(act));
            if payment(s, act)?.0 {
                paying.push(made_by_own_terms(act));
            }
        }
        let sets = if paying.is_empty() { all } else { paying };
        match sets.first() {
            Some(first) => {
                let mut chosen = 0u8;
                for _ in 0..first.count_ones() {
                    let offered = (sets.iter().filter(|&&set| set & chosen == chosen))
                        .fold(0, |offered, set| offered | (set & !chosen));
                    chosen |= super::super::devotion::ask(s, t, sink, player, slot, offered)?;
                }
                Some(chosen)
            }
            // A replacement changes what it makes, and is chosen below.
            None => None,
        }
    } else {
        None
    };
    let mut activations = of_ability.filter(move |a| {
        a.number == number
            && a.x == x
            && color.is_none_or(|color| a.original_kind == color)
            && colors.is_none_or(|colors| made_by_own_terms(a) == colors)
    });
    let first = activations.next().expect("an offered extra mana ability");
    let (act, (price_spend, made, restricted_made)) = if let Some((base, _)) = first.replacement {
        let mut choices = Vec::new();
        let mut allowed = Vec::new();
        for act in std::iter::once(first).chain(activations) {
            let (_, product) = act
                .replacement
                .expect("the ability uses the same replacements");
            let (payable, plan) = payment(s, act)?;
            if payable {
                allowed.push(product);
            }
            choices.push((act, product, payable, plan));
        }
        let changes = super::super::changes::matching(s, t, (s.controller(slot), slot))?;
        let product = changes.choose_from(s, sink, player, base, &allowed)?;
        if product
            .mana
            .is_some_and(|mana| !mana.colors.is_power_of_two())
        {
            let ways = (choices.iter()).filter(|&&(_, result, ..)| product.covers(result));
            // The player chooses the color of the replaced mana, among those that leave the rest
            // payable. Each is an activation that makes only that one.
            let mut of_colors = Vec::new();
            for &(act, ..) in ways {
                for k in (0..KINDS).filter(|k| act.terms[0].kinds & (1 << k) != 0) {
                    let mut of_color = *act;
                    of_color.terms[0].kinds = 1 << k;
                    let (payable, plan) = payment(s, &of_color)?;
                    of_colors.push((of_color, payable, plan));
                }
            }
            let any_pays = of_colors.iter().any(|&(_, payable, _)| payable);
            of_colors.retain(|&(_, payable, _)| payable || !any_pays);
            let offered = (of_colors.iter()).fold(0, |all, (act, ..)| all | act.terms[0].kinds);
            let color = super::super::devotion::ask(s, t, sink, player, slot, offered)?;
            of_colors.retain(|(act, ..)| act.terms[0].kinds == color);
            let &(act, _, plan) = of_colors.first().expect("a color offered");
            pay_planned(s, t, sink, (player, slot), &act, plan, &paying)?;
            return Ok((remaining, None));
        }
        // One product may be planned in several ways, by what the player's kinds of mana add.
        let planned = |only_payable: bool| {
            (choices.iter())
                .find(|&&(_, result, payable, _)| result == product && (payable || !only_payable))
        };
        let &(act, _, _, plan) = planned(true)
            .or_else(|| planned(false))
            .expect("every legal replacement outcome is planned");
        (act, plan)
    } else {
        // The ways to make kinds of mana that a triggered mana ability adds to
        // ([`super::additions`]): the first that leaves the rest payable.
        let (mut payable, plan) = payment(s, first)?;
        let mut chosen = (first, plan);
        for act in activations {
            if payable {
                break;
            }
            let (pays, plan) = payment(s, act)?;
            if pays {
                payable = true;
                chosen = (act, plan);
            }
        }
        chosen
    };
    let plan = (price_spend, made, restricted_made);
    pay_planned(s, t, sink, (player, slot), act, plan, &paying)?;
    Ok((remaining, None))
}

/// Carries out `act` of the permanent in `slot` as `plan` says.
fn pay_planned<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (player, slot): (Seat, L::Slot),
    act: &RichActivation<L::Mana>,
    (price_spend, made, restricted_made): ActivationPayment<L::Mana>,
    paying: &Paying<L>,
) -> Result<(), Full> {
    // The cards are revealed already.
    let act = &RichActivation { number: 0, ..*act };
    sink.together();
    let activated = activate_extra_step(
        s,
        t,
        sink,
        player,
        slot,
        act,
        price_spend,
        made,
        restricted_made,
        paying,
    );
    sink.apart();
    activated
}

/// One activation of the extra source at `extra`.
fn one_of<L: Layout>(extra: usize) -> Taps<L> {
    let mut used: Taps<L> = Table::filled(0);
    used[extra] = 1;
    used
}

type ActivationPayment<M> = ([u32; KINDS], [M; KINDS], [M; KINDS]);

/// Finds a pool payment and production that leave the rest of the cost payable.
#[allow(clippy::too_many_arguments)]
fn payment_after_activation<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    player: Seat,
    act: &super::RichActivation<L::Mana>,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    extra_used: &Taps<L>,
    remaining: ManaCost<N, S>,
) -> Result<(bool, ActivationPayment<L::Mana>), Full> {
    let restricted_pool = remembered_by_kind(s, player);
    let after = sources.after(act.takes(), act.exhaust, act.first);
    let sources = after.as_ref().unwrap_or(sources);
    let mut chosen = None;
    // A payment with outlets tries each option and keeps those after which the rest is still
    // payable (`casting::outlets`), which the test below cannot see: there, any way to pay the
    // price is tried.
    let mut first = None;
    each_pool_payment(pool, act.price, &mut |price_spend, pool_after_price| {
        act.each_made_split(&mut |made, restricted_made| {
            let made = act.doubled_made(pool_after_price, restricted_pool, made)?;
            first.get_or_insert((price_spend, made, restricted_made));
            let mut after = pool_after_price;
            for (a, &m) in after.iter_mut().zip(&made) {
                *a = a.checked_add(m).ok_or(Full::here())?;
            }
            if pays_after(act, sources, after, restricted_made, extra_used, remaining)? {
                chosen = Some((price_spend, made, restricted_made));
                return Ok(false);
            }
            Ok(true)
        })
    })?;
    Ok((
        chosen.is_some(),
        chosen.or(first).expect("a pool payment of the price"),
    ))
}

/// [`payment_after_activation`] where what made the mana says whether it pays `remaining`, which the
/// amounts of each kind don't: each way is tried on a copy of the state.
#[cold]
#[inline(never)]
fn payment_by_source<L: Layout, N: vellum_kernel::UnsignedNumber, S: SymbolCount>(
    (s, t, player, slot): (&State<L>, &GameTable, Seat, L::Slot),
    act: &super::RichActivation<L::Mana>,
    pool: [L::Mana; KINDS],
    remaining: ManaCost<N, S>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<(bool, ActivationPayment<L::Mana>), Full> {
    let act = &super::RichActivation { number: 0, ..*act };
    let restricted_pool = remembered_by_kind(s, player);
    let mut chosen = None;
    let mut first = None;
    each_pool_payment(pool, act.price, &mut |price_spend, pool_after_price| {
        act.each_made_split(&mut |made, restricted_made| {
            let made = act.doubled_made(pool_after_price, restricted_pool, made)?;
            let way = (price_spend, made, restricted_made);
            first.get_or_insert(way);
            let pays = crate::coverage::without_recording(|| {
                let mut after = s.clone();
                let sink = &mut Sink::off();
                let (price, made, restricted) = way;
                activate_extra_step(
                    &mut after, t, sink, player, slot, act, price, made, restricted, &paying,
                )?;
                payable(&after, t, player, remaining, exclude, paying)
            })?;
            if pays {
                chosen = Some(way);
            }
            Ok(!pays)
        })
    })?;
    Ok((
        chosen.is_some(),
        chosen.or(first).expect("a pool payment of the price"),
    ))
}

/// The kind of the counters that `ability` of the permanent in `slot` removes as many of as its
/// controller says ([`crate::table::counted_removal`]).
fn removal_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: vellum_card::ObjectAbility,
) -> Option<vellum_card::CounterKind> {
    (s.abilities(t, slot))
        .find(|&(id, _)| id == ability)
        .and_then(|(_, a)| crate::table::counted_removal(a))
}

/// The kinds that the terms of the tapped ability itself make in `act`.
fn made_by_own_terms<M: vellum_kernel::UnsignedNumber>(act: &super::RichActivation<M>) -> u8 {
    act.own_terms()
        .iter()
        .fold(0, |made, term| made | term.kinds)
}
