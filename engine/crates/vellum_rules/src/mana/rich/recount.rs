//! Payments that sacrifice beside a priced source whose amount is counted from the game, such
//! as "{1}, {T}: Add {G} for each creature you control." beside a creature that sacrifices
//! itself for mana: the plan search counts the amount before the payment, so each plan it
//! makes is tried on a copy of the state, and the amount read as the source is activated.
//!
//! Implements: none. Checks the plans the parent module makes.

use vellum_card::mana::SymbolCount;
use vellum_kernel::{Number, UnsignedNumber};

use crate::card::{ManaColor, ManaCost};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Table};
use crate::replacement::event::{self, Sink};
use crate::state::State;
use crate::table::GameTable;

use super::super::changes::{MatchingChanges, matching};
use super::super::pay::tapped_source;
use super::super::remembered::Paying;
use super::super::solver::{Plan, PlanRef};
use super::super::sources::Sources;
use super::super::{KINDS, hand};
use super::carry::{Op, Slots, activate_class, activate_extra_step, order};
use super::payability::exact_concrete_spend;
use super::terms::total_now;
use super::{RichActivation, Sequence, Step, each_plan, pays_from_state};

/// Whether a plan of `sources` may sacrifice a permanent that a priced source counts, between
/// that price's payment and the mana it makes, or one that is counted by what is added to a
/// source's mana.
pub(super) fn counts_permanents<L: Layout>(sources: &Sources<L>) -> bool {
    sources.has_consumed
        && (sources.extras.iter())
            .flat_map(|extra| &extra.activations)
            .any(|act| act.counts_others || act.counted && !act.price.is_zero())
}

/// Whether `sources` has an activation that doubles unspent mana in the pool after its price.
pub(super) fn has_doubler<L: Layout>(sources: &Sources<L>) -> bool {
    (sources.extras.iter())
        .flat_map(|extra| &extra.activations)
        .any(RichActivation::doubles_unspent)
}

/// Whether a plan of `sources` must be settled on a copy of the state: either because a
/// sacrifice can change what a counted source makes, or because an activation doubles unspent
/// mana in the pool.
pub(super) fn applies<L: Layout>(sources: &Sources<L>) -> bool {
    counts_permanents(sources) || has_doubler(sources)
}

/// [`super::pays`] with `sources` already built.
#[cold]
#[inline(never)]
pub(in crate::mana) fn pays_with_sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    sources: &Sources<L>,
) -> Result<bool, Full> {
    if cost.has_other_ways() {
        return crate::mana::monocolored::any(cost, &mut |cost| {
            pays_with_sources(s, t, player, cost, sources)
        });
    }
    if !pays_as_counted(s, player, cost, sources)? {
        return Ok(false);
    }
    if !applies(sources) && !sources.is_limited() {
        return Ok(true);
    }
    let mut pays = false;
    let total = cost.total(0);
    each_plan(
        s,
        t,
        player,
        cost,
        sources,
        (false, false),
        &mut |p, seq| {
            let sequence = Some(&seq);
            pays = sources.keeps_limit(PlanRef { plan: &p, sequence }, total, 0);
            !pays
        },
    )?;
    Ok(pays)
}

/// [`pays_with_sources`] with every counted amount as the board is before the payment, which
/// says yes to every payable cost, and also to one that only a sacrifice pays which lowers
/// what a counted source then makes.
pub(super) fn pays_as_counted<L: Layout>(
    s: &State<L>,
    player: Seat,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    sources: &Sources<L>,
) -> Result<bool, Full> {
    if sources.extras.is_empty() {
        return Ok(false);
    }
    let pool = sources.pool(s, player);
    pays_from_state(pool, sources, &Table::filled(0), 0, &Table::filled(0), cost)
}

/// Makes `plan`'s activations on a copy of the state, in the order the payment makes them, and
/// writes to `seq` what each counted source makes then (see [CR 605.3b]: "An activated mana
/// ability doesn't go on the stack, so it can't be targeted, countered, or otherwise responded
/// to. Rather, it resolves immediately after it is activated"), with what that leaves of the
/// `rest` of the cost's payment. False if the plan no longer pays.
///
/// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    sources: &Sources<L>,
    plan: &mut Plan<L>,
    seq: &mut Sequence<L::Mana>,
    rest: ManaCost<impl UnsignedNumber, impl SymbolCount>,
) -> Result<bool, Full> {
    let Some(order) = order(sources, plan, seq, sources.pool(s, player)) else {
        return Ok(false);
    };
    // What the plan leaves and spends, which a changed amount changes.
    let mut pool = [0u64; KINDS];
    for ((p, &left), &spent) in pool.iter_mut().zip(&plan.left).zip(&seq.final_spend) {
        *p = left.to_u64() + spent.to_u64();
    }
    let board = s;
    let paid = crate::coverage::without_recording(|| -> Result<bool, Full> {
        let mut after = s.clone();
        let s = &mut after;
        let sink = &mut Sink::off();
        let mut slots = Slots::of(s, t, sources, plan, seq, player)?;
        let mut restricted_made = [0u64; KINDS];
        for op in order {
            match op {
                Op::Plain(at) => {
                    let (ci, color) = seq.plain[at];
                    let slot = slots.plain(usize::from(ci));
                    let c = &sources.classes()[usize::from(ci)];
                    let color = ManaColor::ALL[usize::from(color)];
                    if c.is_hand() {
                        hand::activate(s, t, sink, player, slot, color)?;
                    } else if c.is_restricted() {
                        // Its mana pays no price, and it sacrifices nothing.
                        let permanent = tapped_source(s, slot);
                        event::set_tapped(s, t, sink, permanent, true)?;
                        restricted_made[color.index()] += u64::from(c.amount);
                    } else {
                        let permanent = tapped_source(s, slot);
                        let ci = usize::from(ci);
                        activate_class(s, t, sink, sources, ci, permanent, color)?;
                    }
                }
                Op::Step(at) => {
                    let extra = &sources.extras[usize::from(seq.steps[at].extra)];
                    if super::paid_life::carry_out(s, t, sink, player, extra, &seq.steps[at])? {
                        continue;
                    }
                    let slot = slots.step(s, t, sink, sources, &seq.steps[at])?;
                    let step = &mut seq.steps[at];
                    let act = &sources.extras[usize::from(step.extra)].activations[step.activation];
                    let held = s.player(player).mana().amounts();
                    if (held.iter().zip(&step.price_spend))
                        .any(|(&held, &price)| held.to_u64() < u64::from(price))
                    {
                        return Ok(false);
                    }
                    if (act.counted || act.counts_others || act.doubles_unspent != 0)
                        && !recount(board, s, t, slot, sources, step, &mut pool, restricted_made)?
                    {
                        return Ok(false);
                    }
                    activate_extra_step(
                        s,
                        t,
                        sink,
                        player,
                        slot,
                        act,
                        step.price_spend,
                        step.made,
                        step.restricted_made,
                        // What is added for this payment alone pays no price.
                        &Paying::NOTHING,
                    )?;
                }
            }
        }
        Ok(true)
    })?;
    if !paid {
        return Ok(false);
    }
    let mut left = [L::Mana::ZERO; KINDS];
    for (l, &n) in left.iter_mut().zip(&pool) {
        *l = L::Mana::try_from_u64(n).ok_or(Full::here())?;
    }
    let Some(spend) = exact_concrete_spend::<L::Mana>(left, rest) else {
        return Ok(false);
    };
    for (l, &n) in left.iter_mut().zip(&spend) {
        *l -= n;
    }
    plan.left = left;
    seq.final_spend = spend;
    Ok(true)
}

/// Writes to `step` what its source, now in `slot`, makes as `s` is, and changes the `pool` by as much.
/// The payment was planned on `board`. False if the source no longer makes what the plan needs.
#[allow(clippy::too_many_arguments)]
fn recount<L: Layout>(
    board: &State<L>,
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    sources: &Sources<L>,
    step: &mut Step<L::Mana>,
    pool: &mut [u64; KINDS],
    restricted_made: [u64; KINDS],
) -> Result<bool, Full> {
    let extra = &sources.extras[usize::from(step.extra)];
    let act = &extra.activations[step.activation];
    if act.doubles_unspent != 0 && !act.counted && !act.counts_others {
        let player = s.controller(slot);
        let mut base = [0u64; KINDS];
        for term in act.terms() {
            if term.kinds.is_power_of_two() {
                base[term.kinds.trailing_zeros() as usize] += term.amount.to_u64();
            }
        }
        for (k, made) in step.made.iter_mut().enumerate() {
            if act.doubles_unspent & (1 << k) == 0 {
                continue;
            }
            let was = made.to_u64();
            let unspent = u64::try_from(s.player(player).unspent_mana_of(ManaColor::ALL[k]))
                .unwrap_or(0)
                .saturating_add(restricted_made[k])
                .saturating_sub(u64::from(step.price_spend[k]));
            let is = unspent
                .checked_mul(act.doubles_multiplier)
                .and_then(|n| n.checked_add(base[k]))
                .ok_or(Full::here())?;
            *made = L::Mana::try_from_u64(is).ok_or(Full::here())?;
            pool[k] = (pool[k] + is).saturating_sub(was);
        }
        return Ok(true);
    }
    let mut kept = kept(act);
    let mut added = [0; 2];
    if act.counts_others {
        let member = (extra.members).min(|m| m).expect("an extra has a member");
        let was = matching(board, t, (board.controller(member), member))?;
        let now = matching(s, t, (s.controller(slot), slot))?;
        let made = &mut step.made;
        if !add_again::<L>([&was, &now], made, pool, &mut kept)? {
            return Ok(false);
        }
        added = [was, now].map(|of| of.type_produced + of.added_as.type_produced);
    }
    let planned = (step.made.iter().chain(&step.restricted_made))
        .map(|n| n.to_u64())
        .sum::<u64>()
        .saturating_sub(act.total_reserved());
    // What a basic land type's own ability makes counts nothing, so only the
    // additions can have changed.
    let now = match act.ability {
        Some(_) => total_now(s, t, slot, act)?,
        None => (planned + added[1]).saturating_sub(added[0]),
    };
    let mut less = planned.saturating_sub(now);
    let mut more = now.saturating_sub(planned);
    for (k, made) in step.made.iter_mut().enumerate() {
        let was = made.to_u64();
        if was == 0 {
            continue;
        }
        let cut = less.min(was.saturating_sub(kept[k]));
        less -= cut;
        let is = was - cut + std::mem::take(&mut more);
        *made = L::Mana::try_from_u64(is).ok_or(Full::here())?;
        pool[k] = (pool[k] + is).saturating_sub(was);
    }
    Ok(act.counted || less == 0)
}

/// Changes what a source `made`, and with it the `pool` and what is `kept`, from the mana of a fixed
/// color that the changes to its mana added as the payment was planned to what they add now, which
/// counts permanents too ([`vellum_card::Added::Counted`]). False if the plan made less than that.
fn add_again<L: Layout>(
    [was, now]: [&MatchingChanges<L::Slot>; 2],
    made: &mut [L::Mana; KINDS],
    pool: &mut [u64; KINDS],
    kept: &mut [u64; KINDS],
) -> Result<bool, Full> {
    for (k, made) in made.iter_mut().enumerate() {
        let (less, more) = (was.fixed[k], now.fixed[k]);
        let planned = made.to_u64();
        let Some(is) = (planned.checked_add(more)).and_then(|total| total.checked_sub(less)) else {
            return Ok(false);
        };
        *made = L::Mana::try_from_u64(is).ok_or(Full::here())?;
        pool[k] = (pool[k] + is).saturating_sub(planned);
        kept[k] = (kept[k] + more).saturating_sub(less);
    }
    Ok(true)
}

/// By kind, the mana that `act` was planned to make however few permanents share its source's
/// name: what each term of one kind makes. A sacrifice of another of them takes away only what was
/// added for it ([`vellum_card::Added::TypeProducedPerNamesake`]). Nothing where a term of the ability itself is
/// counted.
fn kept<M: UnsignedNumber>(act: &RichActivation<M>) -> [u64; KINDS] {
    let mut kept = [0; KINDS];
    if act.counts_others && !act.counted {
        let terms = if act.restricted {
            act.extra_terms()
        } else {
            act.terms()
        };
        for term in terms.iter().filter(|term| term.kinds.is_power_of_two()) {
            kept[term.kinds.trailing_zeros() as usize] += term.amount.to_u64();
        }
    }
    kept
}

/// Whether `plan`, which pays `cost` with no restricted or remembered mana, still pays it with
/// one of its activations left out.
#[cold]
#[inline(never)]
pub(super) fn wasteful<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    sources: &Sources<L>,
    plan: &Plan<L>,
    seq: &Sequence<L::Mana>,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
) -> Result<bool, Full> {
    let restricted = [seq.restricted_spend, seq.colored_spend] != [[0; KINDS]; 2];
    if plan.remembered != 0 || restricted || sources.counts_for_snow() {
        return Ok(false);
    }
    let held: [u64; KINDS] =
        std::array::from_fn(|k| plan.left[k].to_u64() + seq.final_spend[k].to_u64());
    for at in 0..seq.plain.len() + seq.steps.len() {
        let mut fewer = plan.clone();
        let mut rest = seq.clone();
        let mut pool = held;
        if at < seq.plain.len() {
            let (ci, color) = rest.plain.remove(at);
            let c = &sources.classes()[usize::from(ci)];
            if c.is_restricted() {
                continue;
            }
            fewer.taps[usize::from(ci)] -= 1;
            let k = usize::from(color);
            let Some(n) = pool[k].checked_sub(c.amount.into()) else {
                continue;
            };
            pool[k] = n;
        } else {
            let step = rest.steps.remove(at - seq.plain.len());
            let mut short = false;
            for (k, p) in pool.iter_mut().enumerate() {
                let with_price = *p + u64::from(step.price_spend[k]);
                match with_price.checked_sub(step.made[k].to_u64()) {
                    Some(n) => *p = n,
                    None => short = true,
                }
            }
            if short {
                continue;
            }
        }
        for (k, &n) in pool.iter().enumerate() {
            fewer.left[k] = L::Mana::try_from_u64(n).ok_or(Full::here())?;
        }
        rest.final_spend = [L::Mana::ZERO; KINDS];
        if settle(s, t, player, sources, &mut fewer, &mut rest, cost)? {
            return Ok(true);
        }
    }
    Ok(false)
}
