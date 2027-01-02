//! The priced activations and searches a rich payment can do without: those whose every plan
//! is wasteful, or would never be offered beside the plans the plain path found.
//!
//! Implements: none. Prunes the search of `mana::rich::plans`.

use vellum_card::mana::SymbolCount;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::card::ManaCost;
use crate::fixed::Full;
use crate::layout::{Layout, Table};

use super::super::solver::{RankedPlans, RememberedSet};
use super::super::sources::Sources;
use super::super::units::pay_unit;
use super::super::{KINDS, Taps};
use super::extra::Priced;
use super::pays_from_state;
use super::plans::plan_taps;
use super::walk::{Free, add_symbols, is_free};
use super::waste::Judged;

/// Whether no rich plan could be offered beside the plans in `out` of a payment `total` mana
/// strong from `init_pool` and `sources`, so [`super::plans::plans`] need not search. Where
/// every source and pool unit is one mana of a kind, no plan sacrifices, spends remembered
/// mana, gets a rider or costs life, and each activation of an extra makes at most one mana, a
/// rich plan either leaves mana in the pool or leaves none:
///
/// - One that leaves mana has a unit that pays no symbol of the cost or of a price. Without the
///   source that made it, or the activation that made it, whose price then needs paying no
///   more, the rest still pay, so the plan is wasteful ([`is_wasteful`]).
/// - One that leaves none has the outcome of a plain plan that leaves none
///   ([`Sources::outcome`]) and taps at least `total` sources: each activation is one tap and
///   makes at most one mana, as each plain source does.
///
/// So once the plan of that outcome in `out`, which [`super::plans::plans`] compares a
/// candidate of it with, taps no more than `total` sources, every rich plan is wasteful or the
/// same outcome tapping no fewer, and none is offered. With Talon Gates of Madara on the
/// battlefield, nearly every payment the plain path finds is such a plan.
///
/// A plain plan also wins when the only activations that make more than one mana get all of it
/// by removing counters, and leaving any of their mana unspent would remove one counter too many
/// ([`removes_too_many`]). For any color with mana left, the last source to make it must then
/// have made one unit and can be omitted. Its own price no longer needs paying, and after it
/// there is no more mana of that color to add, so the leftover unit can cover its absence.
/// With an empty pool at the end, either the rich plan removed counters or each activation made
/// at most one mana. The plain plan wins on counters first and then on taps.
pub(super) fn offers_nothing<L: Layout>(
    sources: &Sources<L>,
    init_pool: [L::Mana; KINDS],
    total: u64,
    out: &RankedPlans<L>,
) -> bool {
    let units = !sources.has_memory()
        && sources.watched.is_none()
        && !sources.has_consumed
        && sources.remembered().is_empty()
        && init_pool.iter().all(|n| n.is_zero())
        && sources
            .classes()
            .iter()
            .all(|c| c.amount == 1 && !c.is_restricted() && c.twin().is_none() && !c.is_costly());
    if !units {
        return false;
    }
    let empty_outcome = ([L::Mana::ZERO; KINDS], 0, 0, 0, 0, (false, 0));
    let Some(plan) = out
        .plans()
        .iter()
        .find(|&q| sources.outcome(q) == empty_outcome)
    else {
        return false;
    };
    if u64::try_from(plan_taps(plan)).expect("tap count fits") > total {
        return false;
    }
    let priced = (0..sources.extras.len()).all(|ei| {
        !is_free(sources, ei)
            && sources.extras[ei].activations.iter().all(|act| {
                !act.restricted
                    && !act.consumed
                    && !act.rider
                    && !act.doubles_unspent()
                    && act.total_mana() <= 1
            })
    });
    priced
        || (plan.sequence.is_none()
            && !sources.counts_for_snow()
            && sources
                .extras
                .iter()
                .flat_map(|extra| &extra.activations)
                .all(|act| {
                    !act.consumed
                        && !act.restricted
                        && !act.rider
                        && !act.untaps
                        && !act.exerts
                        && !act.limited
                        && !act.conditional
                        && !act.counted
                        && !act.counts_others
                        && !act.doubles_unspent()
                        && act.puts.is_none()
                        && act.damage == 0
                        && act.toll.is_none()
                        && act.first == super::super::firsts::FirstUse::None
                        && act.total_reserved() == 0
                        && (act.total_mana() <= 1
                            || (act.removes.is_some()
                                && act.number > 0
                                && act.spare == 1
                                && act.extra_terms().is_empty()
                                && act.type_produced.is_zero()))
                }))
}

/// The kinds of mana every unit that could pay a price can be, where a plan makes at most one
/// priced activation and a price is paid only by tapping plain sources that each make one mana:
/// no floating or remembered mana, no free extra, and one activation of a priced extra at most.
/// `None` where those do not hold.
///
/// A search that taps no class of a source's larger amount (`tap_alternatives` false) reads
/// such a source as its class of the smaller amount alone, a plain one.
pub(super) fn recolored_kinds<L: Layout>(
    sources: &Sources<L>,
    free: &[Free<L::Mana>],
    init_pool: [L::Mana; KINDS],
    tap_alternatives: bool,
) -> Option<u8> {
    let priced: u16 = (0..sources.extras.len())
        .filter(|&ei| !is_free(sources, ei))
        .map(|ei| u16::from(sources.extras[ei].count))
        .sum();
    if priced != 1
        || sources.remembers()
        || !sources.remembered().is_empty()
        || !free.is_empty()
        || init_pool.iter().any(|n| !n.is_zero())
    {
        return None;
    }
    let mut kinds = u8::MAX;
    let classes = sources.classes();
    for class in classes {
        if !tap_alternatives && class.is_alternative() {
            continue;
        }
        let plain_twin = !tap_alternatives
            && class
                .twin()
                .is_some_and(|tw| classes[usize::from(tw)].is_alternative());
        if class.amount != 1 || class.is_restricted() || (class.twin().is_some() && !plain_twin) {
            return None;
        }
        kinds &= class.kinds;
    }
    Some(kinds)
}

/// What makes a priced activation's mana one a plan can do without ([`only_wasteful`]).
pub(super) struct Spare {
    /// [`recolored_kinds`].
    pub(super) recolored: Option<u8>,
    /// The kinds of mana some symbol of the cost or of a price needs, where every price is
    /// generic: mana of other kinds pays only generic mana or is left in the pool.
    pub(super) needed: Option<u8>,
}

/// Whether `price` has only generic mana.
pub(super) fn generic_only(price: ManaCost) -> bool {
    price.x == 0 && price.hybrid.is_empty() && price.symbols.iter().all(|&n| n == 0)
}

/// Whether every plan making `option` is wasteful ([`is_wasteful`]), so the search may
/// leave it out. It turns a generic price into no more mana than the price, and its source
/// makes no more than the price at once, so a plan making it taps sources that make at least
/// what it pays with one fewer activation, as [`is_wasteful`] asks. Without it, the mana
/// that paid the price pays all its mana paid, where either:
///
/// - every unit that could pay the price can be each kind it makes ([`Spare::recolored`]), so
///   the sources that paid the price make that mana instead. With Yavimaya, Cradle of Growth
///   making every land a Forest, Talon Gates of Madara's "{1}, {T}: Add one mana of any color"
///   for {G} is such an option;
/// - or no symbol needs a kind it makes ([`Spare::needed`]), so that mana pays only generic
///   mana or is left in the pool, as the mana that paid the price can be. Talon Gates of
///   Madara's ability for {B} is such an option when paying for a white and blue spell.
pub(super) fn only_wasteful<L: Layout>(
    option: &Priced<L::Mana>,
    sources: &Sources<L>,
    spare: &Spare,
) -> bool {
    let price = option.price;
    let made: u64 = option.made.iter().map(|m| m.to_u64()).sum();
    let kinds = (0..KINDS)
        .filter(|&k| !option.made[k].is_zero())
        .fold(0u8, |m, k| m | (1 << k));
    let spare_kinds = spare.recolored.is_some_and(|all| kinds & !all == 0)
        || spare.needed.is_some_and(|needed| kinds & needed == 0);
    spare_kinds
        && option.doubles_unspent == 0
        && !sources.remembers()
        && generic_only(price)
        && price.generic > 0
        && option.restricted_made.iter().all(|m| m.is_zero())
        && made <= u64::from(price.generic)
        && sources.extras[usize::from(option.extra)].most <= u64::from(price.generic)
}

/// What a plan that exerts a permanent for mana with a rider makes that activation for: the extra
/// it activates, its price and its mana, which only the spell takes.
pub(super) struct Exerted<M> {
    pub(super) extra: u16,
    pub(super) price: ManaCost,
    pub(super) restricted_made: [M; KINDS],
}

impl<M: vellum_kernel::UnsignedNumber> Exerted<M> {
    /// The first such activation of a plan's `steps`.
    pub(super) fn of<L: Layout<Mana = M>>(
        sources: &Sources<L>,
        steps: &[super::Step<M>],
    ) -> Option<Self> {
        if !super::has_rider(&sources.extras) {
            return None;
        }
        steps.iter().find_map(|step| {
            let act = &sources.extras[usize::from(step.extra)].activations[step.activation];
            (act.exerts && act.rider).then_some(Exerted {
                extra: step.extra,
                price: act.price,
                restricted_made: step.restricted_made,
            })
        })
    }
}

/// Whether a plan whose activations are `steps` removes more counters for its mana than it needs
/// ([`super::RichActivation::spare`]): it leaves unspent, in `left` of `pool`, what is in the pool
/// after the last activation, or in `restricted_left`, the mana that one counter fewer would not
/// have made. The plan that removes one fewer pays too, and is offered in its place. What a
/// trigger adds to the tap, as Wild Growth's {G}, comes with one counter fewer as well, so leaving
/// that unspent says nothing. Nor does mana left of what a later activation made where a price
/// paid before that activation needs what the counter made: the {2} of Cabal Coffers may take
/// both {B} that Black Mana Battery makes with one counter, whatever Coffers leaves unspent
/// (see [CR 605.3c](https://yawgatog.com/resources/magic-rules/#R6053c)): "Once a player begins
/// to activate a mana ability, that ability can't be activated again until it has resolved."
pub(super) fn removes_too_many<L: Layout>(
    sources: &Sources<L>,
    steps: &[super::Step<L::Mana>],
    (pool, left): (&[L::Mana; KINDS], &[L::Mana; KINDS]),
    restricted_spend: &[u32; KINDS],
) -> bool {
    let activation = |step: &super::Step<L::Mana>| {
        &sources.extras[usize::from(step.extra)].activations[step.activation]
    };
    steps.iter().enumerate().any(|(i, step)| {
        let act = activation(step);
        let spare = act.spare;
        let over = |k: usize| {
            let made: u64 = steps.iter().map(|s| s.restricted_made[k].to_u64()).sum();
            let restricted_left = made.saturating_sub(restricted_spend[k].into());
            // At least this much of the kind is the counters' own.
            let own = step.made[k].to_u64().saturating_sub(added(act, k));
            (own >= spare
                && left[k].to_u64() >= spare
                && prices_spare(&steps[i + 1..], pool[k].to_u64(), k, spare))
                || (step.restricted_made[k].to_u64() >= spare && restricted_left >= spare)
        };
        spare > 0 && (0..KINDS).any(over)
    })
}

/// Whether each price that the activations `later` pay with mana of kind `k` leaves `spare` of it
/// in the pool, which holds `pool` of it once all of them have resolved.
fn prices_spare<M: vellum_kernel::UnsignedNumber>(
    later: &[super::Step<M>],
    pool: u64,
    k: usize,
    spare: u64,
) -> bool {
    let mut after = pool;
    later.iter().rev().all(|step| {
        let paid = after.saturating_sub(step.made[k].to_u64());
        let price = u64::from(step.price_spend[k]);
        after = paid.saturating_add(price);
        price == 0 || paid >= spare
    })
}

/// The most mana of the kind at `k` that triggers add to what `act` itself makes.
pub(in crate::mana) fn added<M: vellum_kernel::UnsignedNumber>(
    act: &super::RichActivation<M>,
    k: usize,
) -> u64 {
    (act.extra_terms().iter())
        .filter(|term| term.kinds & (1 << k) != 0)
        .fold(act.type_produced.to_u64(), |sum, term| {
            sum.saturating_add(term.amount.to_u64())
        })
}

/// The most mana a payment of `cost` has a use for: the cost, and every price its sources ask.
pub(super) fn most_needed<L: Layout>(sources: &Sources<L>, cost: u64) -> u64 {
    sources.extras.iter().fold(cost, |need, extra| {
        let prices = extra.activations.iter().map(|act| act.price.total(0));
        need.saturating_add(prices.max().unwrap_or(0).saturating_mul(extra.count.into()))
    })
}

/// Whether `act` removes more counters than any payment that has a use for `need` mana needs: one
/// fewer would make that much of the counters' own kind of mana. What a trigger adds to the tap may be
/// of another kind and is no substitute: with Wild Growth on Fountain of Cho, one counter makes
/// {W}{G}, which is two mana but does not pay {W}{W}.
pub(super) fn beyond_need<M: vellum_kernel::UnsignedNumber>(
    act: &super::RichActivation<M>,
    need: u64,
) -> bool {
    if act.spare == 0 {
        return false;
    }
    let own = act.own_terms();
    let one_kind = own.windows(2).all(|pair| pair[0].kinds == pair[1].kinds);
    let made = own
        .iter()
        .fold(0u64, |sum, term| sum.saturating_add(term.amount.to_u64()));
    one_kind && made.saturating_sub(act.spare) >= need
}

/// How many counters the activations of `sequence` remove where their controller says how many.
pub(super) fn counters_removed<L: Layout>(
    extras: &[super::Extra<L>],
    sequence: Option<&super::Sequence<L::Mana>>,
) -> u64 {
    sequence.map_or(0, |seq| {
        (seq.steps.iter())
            .map(|st| &extras[usize::from(st.extra)].activations[st.activation])
            .filter(|act| act.removes.is_some())
            .map(|act| u64::from(act.number))
            .sum()
    })
}

/// Whether the plan of `taps`, `extra_used` and `steps` is wasteful ([`is_wasteful_beside`]).
///
/// An activation that removes a number of counters its controller says counts as the mana it
/// makes for that number, not as the most its source could make: tapping three lands and
/// removing one counter is no waste where removing four would pay alone. Only an activation
/// without a mana price can put its mana in the pool up front. A priced one must stay in the
/// sequence (see [CR 605.3b]) because it "resolves immediately after it is activated."
///
/// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
#[allow(clippy::too_many_arguments)]
pub(super) fn is_wasteful_plan<L: Layout>(
    init_pool: [L::Mana; KINDS],
    judged: &Judged<'_, L>,
    taps: &Taps<L>,
    extra_used: &Taps<L>,
    rem_used: RememberedSet,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    steps: &[super::Step<L::Mana>],
) -> Result<bool, Full> {
    let all = judged.all();
    let act = |step: &super::Step<L::Mana>| {
        &all.extras[usize::from(step.extra)].activations[step.activation]
    };
    let sources = judged.beside(steps.iter().any(|step| act(step).exerts));
    let removes = |step: &super::Step<L::Mana>| act(step).removes.is_some() && act(step).number > 0;
    if !steps.iter().any(removes) {
        let exerted = Exerted::of(all, steps);
        return is_wasteful_beside(
            init_pool, sources, taps, extra_used, rem_used, cost, exerted,
        );
    }
    // The payability search tries only the largest removal. For a priced ability, make the
    // plan's choice the largest it can try, so it cannot save a tap by spending more counters.
    let mut limited = None;
    for step in steps {
        let chosen = act(step);
        if !removes(step) || chosen.price.is_zero() {
            continue;
        }
        let i = usize::from(step.extra);
        if chosen.fewer
            || sources.extras[i]
                .activations
                .iter()
                .any(|a| a.number > chosen.number)
        {
            let capped = limited.get_or_insert_with(|| sources.clone());
            let extra = &mut capped.extras[i];
            extra.keep_activations(|a| a.number <= chosen.number);
            for a in &mut extra.activations {
                if a.number == chosen.number {
                    a.fewer = false;
                }
            }
        }
    }
    let sources = limited.as_ref().unwrap_or(sources);
    let free = |step: &&super::Step<L::Mana>| removes(step) && act(step).price.is_zero();
    // The payment without the free counted activation at `without`, if one is named.
    let beside = |without: Option<usize>| -> Result<_, Full> {
        let mut rest: ManaCost<u64, u64> = cost
            .map_generic(vellum_kernel::UnsignedNumber::to_u64)
            .try_map_symbols()
            .expect("wide symbols fit");
        let mut pool = init_pool;
        let mut others = extra_used.clone();
        for (i, step) in steps.iter().enumerate().filter(|(_, step)| free(step)) {
            others[usize::from(step.extra)] -= 1;
            if without == Some(i) {
                continue;
            }
            for (k, &n) in step.restricted_made.iter().enumerate() {
                for _ in 0..n.to_u64() {
                    if !pay_unit(&mut rest, k) {
                        break;
                    }
                }
            }
            for (have, &made) in pool.iter_mut().zip(&step.made) {
                *have = have.checked_add(made).ok_or(Full::here())?;
            }
        }
        Ok((pool, others, rest))
    };
    for (i, _) in steps.iter().enumerate().filter(|(_, step)| free(step)) {
        let (pool, others, rest) = beside(Some(i))?;
        if pays_with_plan(pool, sources, taps, &others, rem_used, rest)? {
            return Ok(true);
        }
    }
    let (pool, others, rest) = beside(None)?;
    is_wasteful(pool, sources, taps, &others, rem_used, rest)
}

/// Whether `pool` and the sources that a plan taps, `taps` of the classes, `extra_used` of the
/// extras and `rem_used` of the remembered mana, pay `cost`.
fn pays_with_plan<L: Layout>(
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    taps: &Taps<L>,
    extra_used: &Taps<L>,
    rem_used: RememberedSet,
    cost: ManaCost<u64, u64>,
) -> Result<bool, Full> {
    let (unused, unused_extra) = unused(sources, taps, extra_used);
    let rem_unused = sources.all_remembered() & !rem_used;
    pays_from_state(pool, sources, &unused, rem_unused, &unused_extra, cost)
}

/// The members of each class and extra that a plan leaves alone.
fn unused<L: Layout>(
    sources: &Sources<L>,
    plan_taps: &Taps<L>,
    extra_used: &Taps<L>,
) -> (Taps<L>, Taps<L>) {
    let mut base_taps: Taps<L> = Table::filled(0);
    for (i, c) in sources.classes().iter().enumerate() {
        if !c.is_twin() {
            let used_here = plan_taps[i] + c.twin().map_or(0, |tw| plan_taps[usize::from(tw)]);
            // Remaining untapped sources in this class; saturating at 0 means none left.
            base_taps[i] = c.count().saturating_sub(used_here);
        }
    }
    let mut base_extra: Taps<L> = Table::filled(0);
    for (i, e) in sources.extras.iter().enumerate() {
        // Remaining unused activations in this extra class; saturating at 0 means none left.
        base_extra[i] = e.count.saturating_sub(extra_used[i]);
    }
    (base_taps, base_extra)
}

/// [`is_wasteful`], where `exerted` is an activation made for what its mana does to the spell, as
/// "If any of that mana is spent on a creature spell, it gains haste until end of turn" does. The
/// spell is paid for without it as often as not, so the plan is wasteful only if it could do
/// without another of its sources and still make this activation.
#[allow(clippy::too_many_arguments)]
pub(super) fn is_wasteful_beside<L: Layout>(
    init_pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    plan_taps: &Taps<L>,
    extra_used: &Taps<L>,
    rem_used: RememberedSet,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    exerted: Option<Exerted<L::Mana>>,
) -> Result<bool, Full> {
    let Some(exerted) = exerted else {
        return is_wasteful(init_pool, sources, plan_taps, extra_used, rem_used, cost);
    };
    // What the other sources pay: the price, and what the activation's mana leaves of the cost.
    let mut rest: ManaCost<u64, u64> = cost
        .map_generic(vellum_kernel::UnsignedNumber::to_u64)
        .try_map_symbols()
        .expect("wide symbols fit");
    for (k, &n) in exerted.restricted_made.iter().enumerate() {
        for _ in 0..n.to_u64() {
            if !pay_unit(&mut rest, k) {
                break;
            }
        }
    }
    rest.generic = (rest.generic).saturating_add(exerted.price.generic.into());
    add_symbols(&mut rest, exerted.price);
    let mut others = extra_used.clone();
    others[usize::from(exerted.extra)] -= 1;
    is_wasteful(init_pool, sources, plan_taps, &others, rem_used, rest)
}

/// Whether `cost` could still be paid from `init_pool` with one fewer extra activation or one
/// fewer plain tap than this plan used. Of a cost with {S} it says no: a source that makes no more
/// mana than the cost needs may be the snow one that pays the {S}.
pub(super) fn is_wasteful<L: Layout>(
    init_pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    plan_taps: &Taps<L>,
    extra_used: &Taps<L>,
    rem_used: RememberedSet,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> Result<bool, Full> {
    if sources.counts_for_snow() {
        return Ok(false);
    }
    if !sources.has_memory() {
        if let Some(wasteful) = super::payability::wasteful_with_free_sources(
            init_pool, sources, plan_taps, extra_used, cost,
        ) {
            return Ok(wasteful);
        }
        if removing_any_falls_short(init_pool, sources, plan_taps, extra_used, cost.total(0)) {
            return Ok(false);
        }
    }
    let (base_taps, base_extra) = unused(sources, plan_taps, extra_used);
    let rem_unused = sources.all_remembered() & !rem_used;
    for (i, &n) in extra_used.as_slice().iter().enumerate() {
        if n == 0 {
            continue;
        }
        let mut fewer = base_extra.clone();
        fewer[i] += 1;
        if pays_from_state(init_pool, sources, &base_taps, rem_unused, &fewer, cost)? {
            return Ok(true);
        }
    }
    for (i, c) in sources.classes().iter().enumerate() {
        if plan_taps[i] == 0 || c.is_twin() {
            continue;
        }
        let mut fewer = base_taps.clone();
        fewer[i] += 1;
        if pays_from_state(init_pool, sources, &fewer, rem_unused, &base_extra, cost)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Upper bounds the mana a plan with one fewer activation could make when every source
/// belongs to just one class and there is no restricted or remembered mana. For a priced
/// activation the gross output is still an upper bound.
fn removing_any_falls_short<L: Layout>(
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    taps: &Taps<L>,
    extra_used: &Taps<L>,
    cost: u64,
) -> bool {
    let mut total: u64 = pool.iter().fold(0u64, |a, n| a.saturating_add(n.to_u64()));
    let mut least = None::<u64>;
    let classes = sources
        .classes()
        .iter()
        .zip(taps.as_slice())
        .map(|(class, &count)| (u64::from(class.amount), count));
    let extras = sources
        .extras
        .iter()
        .zip(extra_used.as_slice())
        .map(|(extra, &count)| (extra.most, count));
    for (amount, count) in classes.chain(extras) {
        if count != 0 {
            total += amount * u64::from(count);
            least = Some(least.map_or(amount, |small| small.min(amount)));
        }
    }
    least.is_none_or(|least| total - least < cost)
}
