//! The payment plans offered: which sources a plan taps and which floating mana it spends.
//!
//! Implements: none. Enumerates mana payments for the engine to offer.

mod choice;
mod costly;
mod floating;
mod spread;

use vellum_card::mana::SymbolCount;
use vellum_kernel::{Number as _, UnsignedNumber, sorting};

use std::cell::Cell;

use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Table};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::colors;
use super::lookahead::{Later, later_costs, looking_ahead, still_payable};
use super::remembered::Paying;
use super::sources::Sources;
pub(super) use super::units::fixed_units;
use super::{KINDS, Taps, units::Supply, units::sum_mana};
pub(super) use choice::MOST_PLANS_WEIGHED;
use choice::Rating;
pub use choice::{Plan, PlanRef, Plans};
pub(super) use choice::{RankedPlans, RememberedSet};
use costly::{costliest_last, drop_costlier, exerted_last, same_price};
use floating::drop_floating_for_nothing;
pub(super) use spread::spent_by_class;

/// Calls `f` with every plan that pays `cost` exactly with no source tapped in vain, in
/// greedy order: the most floating mana first, then the least flexible sources. `f`
/// returns false to stop.
pub(super) fn each_plan<L: Layout>(
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    f: &mut dyn FnMut(&Plan<L>) -> bool,
) -> Result<(), Full> {
    if super::big_pool::should_use::<L>(sum_mana(pool), cost.total(0)) {
        return super::big_pool::each_plan(cost, pool, sources, f);
    }
    each_plan_plain(cost, pool, sources, f)
}

pub(super) fn each_plan_plain<L: Layout>(
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    f: &mut dyn FnMut(&Plan<L>) -> bool,
) -> Result<(), Full> {
    let (total, pool_sum) = (cost.total(0), sum_mana(pool));
    let mut rem = pool_sum;
    if sources.has_memory() {
        rem = rem.saturating_add(u64::try_from(sources.remembered().len()).unwrap_or(u64::MAX));
    }
    for c in sources.classes() {
        rem = rem.saturating_add(u64::from(c.count()) * u64::from(c.amount));
    }
    if rem < total {
        return Ok(());
    }
    let start = if pool_sum == 0 { KINDS } else { 0 };
    let mut plan = Plan::default();
    let w = if sources.has_memory() {
        walk::<L, true>
    } else {
        walk::<L, false>
    };
    w(cost, total, pool, sources, start, 0, 0, rem, &mut plan, f)?;
    Ok(())
}

/// The plan search: positions `0..KINDS` choose floating mana to spend, the next whether to
/// spend each mana that remembers the payment accepts, and the rest how many sources of each
/// class to tap. `must` counts the units that must be spent so far, `have_max` the most mana
/// chosen positions can make together, and `rem` an upper bound on mana from positions still to
/// visit. `MEMORY`: whether the sources have a restricted class or the pool mana that
/// remembers ([`Sources::has_memory`]), so that a search of any other payment reads none of it.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
fn walk<L: Layout, const MEMORY: bool>(
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    total: u64,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    position: usize,
    must: u64,
    have_max: u64,
    rem: u64,
    plan: &mut Plan<L>,
    f: &mut dyn FnMut(&Plan<L>) -> bool,
) -> Result<bool, Full> {
    let classes = sources.classes();
    let remembered = if MEMORY {
        sources.remembered().len()
    } else {
        0
    };
    if position == KINDS + remembered + classes.len() || must == total {
        if !sources.has_several() {
            if must == total && super::units::exact_pays::<L, MEMORY>(cost, sources, plan) {
                let mut left = pool;
                for (l, &spent) in left.iter_mut().zip(&plan.spend) {
                    *l -= spent;
                }
                plan.left = left;
                return Ok(f(plan));
            }
            return Ok(true);
        }
        return match complete::<L, MEMORY>(cost, total, pool, sources, plan)? {
            Some((left, has_several))
                if !has_several || !wasteful::<L, MEMORY>(cost, total, pool, sources, plan)? =>
            {
                plan.left = left;
                Ok(f(plan))
            }
            _ => Ok(true),
        };
    }
    if position < KINDS {
        let held = pool[position].to_u64();
        let next_rem = rem - held;
        for n in (0..=held.min(total - must)).rev() {
            if have_max.saturating_add(n).saturating_add(next_rem) < total {
                break;
            }
            plan.spend[position] = L::Mana::try_from_u64(n).expect("bounded by the pool");
            if !walk::<L, MEMORY>(
                cost,
                total,
                pool,
                sources,
                position + 1,
                must + n,
                have_max + n,
                next_rem,
                plan,
                f,
            )? {
                return Ok(false);
            }
        }
        plan.spend[position] = L::Mana::ZERO;
        return Ok(true);
    }
    if MEMORY && position < KINDS + remembered {
        let bit = 1 << (position - KINDS);
        let next_rem = rem - 1;
        for spent in [true, false] {
            let add = u64::from(spent);
            if must + add > total
                || spent && !sources.spends_in_order(plan.remembered, position - KINDS)
            {
                continue;
            }
            if have_max + add + next_rem < total {
                break;
            }
            plan.remembered = if spent {
                plan.remembered | bit
            } else {
                plan.remembered & !bit
            };
            if !walk::<L, MEMORY>(
                cost,
                total,
                pool,
                sources,
                position + 1,
                must + add,
                have_max + add,
                next_rem,
                plan,
                f,
            )? {
                return Ok(false);
            }
        }
        plan.remembered &= !bit;
        return Ok(true);
    }
    let i = position - KINDS - remembered;
    let class = classes[i];
    let next_rem = rem - u64::from(class.count()) * u64::from(class.amount);
    // A permanent tapped for its other class's mana is tapped for this one's too.
    let room = match class.is_twin().then(|| class.twin()).flatten() {
        Some(twin) if MEMORY => class.count() - plan.taps[usize::from(twin)],
        _ if sources.waits_for_part(i, &plan.taps) => 0,
        _ => class.count(),
    };
    for n in (0..=room).rev() {
        // Every tapped source spends at least one of its mana.
        if must + u64::from(n) > total {
            continue;
        }
        let add_max = u64::from(n) * u64::from(class.amount);
        if have_max + add_max + next_rem < total {
            break;
        }
        plan.taps[i] = n;
        let next_must = must + if class.amount == 1 { u64::from(n) } else { 0 };
        if !walk::<L, MEMORY>(
            cost,
            total,
            pool,
            sources,
            position + 1,
            next_must,
            have_max + add_max,
            next_rem,
            plan,
            f,
        )? {
            return Ok(false);
        }
    }
    plan.taps[i] = 0;
    Ok(true)
}

type Completion<L> = ([<L as Layout>::Mana; KINDS], bool);

/// Checks a plan's tap counts and floating spend: the mana it leaves floating when they pay
/// `cost` exactly, and whether the plan tapped any source making several mana.
fn complete<L: Layout, const MEMORY: bool>(
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    total: u64,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    plan: &Plan<L>,
) -> Result<Option<Completion<L>>, Full> {
    let classes = sources.classes();
    let mut must = sum_mana(plan.spend);
    if MEMORY {
        must = must.saturating_add(u64::from(plan.remembered.count_ones()));
    }
    let mut several_taps = 0u64;
    let mut several_make = 0u64;
    for (i, c) in classes.iter().enumerate() {
        let taps = u64::from(plan.taps[i]);
        if c.amount == 1 {
            must = must.saturating_add(taps);
        } else {
            several_taps += taps;
            several_make += taps * u64::from(c.amount);
        }
    }
    let need = match total.checked_sub(must) {
        Some(n) if several_taps <= n && n <= several_make && (several_taps > 0 || n == 0) => n,
        _ => return Ok(None),
    };
    let subtract_spend = || {
        let mut left = pool;
        for (l, &spent) in left.iter_mut().zip(&plan.spend) {
            *l -= spent;
        }
        left
    };
    if several_taps == 0 {
        return Ok(super::units::exact_pays::<L, MEMORY>(cost, sources, plan)
            .then(|| (subtract_spend(), false)));
    }
    let fixed = fixed_units::<L, MEMORY>(sources, plan);
    let need = u32::try_from(need).unwrap_or(u32::MAX);
    let (spent, pays) = spent_by_class(sources, plan, need, cost, fixed);
    if !pays {
        return Ok(None);
    }
    let mut left = subtract_spend();
    for (i, c) in classes.iter().enumerate() {
        let made = u32::from(plan.taps[i]) * u32::from(c.amount);
        // A restricted source's unspent mana floats as mana that remembers, apart from the
        // pool's counts (see CR 106.6).
        if made > spent[i] && !(MEMORY && c.is_restricted()) {
            let rem = L::Mana::try_from_i64(i64::from(made - spent[i])).ok_or(Full::here())?;
            let fl = &mut left[lowest_kind(c.kinds)];
            *fl = fl.checked_add(rem).ok_or(Full::here())?;
        }
    }
    Ok(Some((left, true)))
}

/// Whether a paying plan taps a source it could leave untapped, spending the same floating
/// mana: three Plains and a Mana Crypt for {3}{W}, when the Crypt and two Plains pay it. The
/// extra source only turns into floating mana, which tapping it later would make as well, so
/// the plan is dominated (§10) and never offered or taken. A snow source that pays an {S} is not
/// extra, though the others make as much mana as the cost takes. No implemented card has a {C} symbol in a
/// cost, so colorless mana left floating is never worth more than the source's own mana.
// Inline in each copy of [`walk`], as it was in the one walk before there were two: called
// apart, it costs the rollout benchmark 1M instructions more.
#[allow(clippy::inline_always)]
#[inline(always)]
fn wasteful<L: Layout, const MEMORY: bool>(
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    total: u64,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    plan: &mut Plan<L>,
) -> Result<bool, Full> {
    (0..sources.classes().len()).try_fold(false, |found, i| {
        if found || plan.taps[i] == 0 {
            return Ok(found);
        }
        plan.taps[i] -= 1;
        let fewer = complete::<L, MEMORY>(cost, total, pool, sources, plan)?.is_some()
            && sources.pays_snow(PlanRef::plain(plan), total);
        plan.taps[i] += 1;
        Ok(fewer)
    })
}

pub(super) fn lowest_kind(kinds: u8) -> usize {
    usize::try_from(kinds.trailing_zeros()).expect("a bit in a u8")
}

/// Offers the plain plan `p` to [`plans`]' list `out`. A plan of the same outcome as one
/// listed replaces it only by keeping more later costs payable, which `rate` measures.
/// Plans of one outcome leave the same mana floating, sacrifice as many sources and, where a
/// source is costly, cost as much ([`Sources::price`]);
/// with `MEMORY` (a payment that can spend mana that remembers), they also spend the same
/// such mana and give the spell the same rider ([`Sources::outcome`]); with `COLORS` (a payment
/// for a spell that reads the colors spent), they spend the same colors. Returns whether `out`
/// is full.
fn offer<L: Layout, const MEMORY: bool, const COLORS: bool>(
    sources: &Sources<L>,
    out: &mut RankedPlans<L>,
    outcomes: &mut L::Queue<u16, 64>,
    rate: &mut dyn FnMut(PlanRef<'_, L>) -> Rating,
    p: &Plan<L>,
) -> bool {
    // The sacrifice count fits below the high bit because Large has 1,024 object slots.
    // Use the high bit for the rider so cached outcomes stay two bytes apiece.
    let rider = u16::from(MEMORY && sources.rides(PlanRef::plain(p)) > 0) << 15;
    // The colors a plan for a spell that reads them spends go in the five bits below it.
    let colors = if COLORS {
        u16::from(p.colors & colors::COLORS) << 10
    } else {
        0
    };
    let outcome = sources.sacrificed(PlanRef::plain(p)) | colors | rider;
    let found = out
        .plans()
        .entries
        .iter()
        .zip(outcomes.iter())
        .position(|(q, &cached)| {
            q.left == p.left
                && cached == outcome
                && (!MEMORY || q.remembered == p.remembered)
                && (!MEMORY
                    || !sources.counts_riders()
                    || sources.rides(PlanRef::plain(q)) == sources.rides(PlanRef::plain(p)))
                && (sources.costly.is_none() || same_price(sources, p, q))
        });
    match found {
        // The first plan of a remainder taps the least flexible sources; a later one
        // replaces it only by keeping more costs payable.
        Some(i) => {
            let first = out.rating(i, rate);
            if first.saturated {
                return false;
            }
            let candidate = rate(PlanRef::plain(p));
            if candidate.value > first.value {
                out.replace_plain(i, p.clone(), candidate);
            }
            false
        }
        None => out.push_plain(p.clone()).is_err() || outcomes.push(outcome).is_err(),
    }
}

/// Offers each plan [`each_plan`] finds that `accepted` takes once for each set of colors its
/// mana can pay `cost` with ([`super::colors`]), for a spell that reads the number of colors
/// spent: two plans tapping the same sources are two choices when one spends more colors.
/// Returns whether `out` is full. Out of line: only a game with such a spell searches this way.
#[cold]
#[inline(never)]
fn offer_colors<L: Layout>(
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    pool: [L::Mana; KINDS],
    sources: &Sources<L>,
    out: &mut RankedPlans<L>,
    outcomes: &mut L::Queue<u16, 64>,
    rate: &mut dyn FnMut(PlanRef<'_, L>) -> Rating,
    accepted: &mut dyn FnMut(PlanRef<'_, L>) -> bool,
) -> Result<bool, Full> {
    let mut full = false;
    let mut failed = false;
    each_plan(cost, pool, sources, &mut |p| {
        if !accepted(PlanRef::plain(p)) {
            return true;
        }
        let Ok(choices) = super::pay::color_choices(sources, cost, p) else {
            failed = true;
            return false;
        };
        let mut colored = p.clone();
        for set in (0..32_u8).filter(|&set| choices & (1 << set) != 0) {
            colored.colors = colors::CHOSEN | set;
            full |= if sources.has_memory() {
                offer::<L, true, true>(sources, out, outcomes, rate, &colored)
            } else {
                offer::<L, false, true>(sources, out, outcomes, rate, &colored)
            };
        }
        !full
    })?;
    if failed { Err(Full::here()) } else { Ok(full) }
}

/// Whether a payment takes a plan, given the scan the plan was found in.
type Accept<'a, L> = &'a mut dyn FnMut(&Sources<L>, PlanRef<'_, L>) -> Result<bool, Full>;

/// [`plans_accepting`](super::plans_accepting) from `sources`, the scan of `player`'s sources
/// for this payment. `check` and `check_all` are its `CHECK` and `CHECK_ALL`. They and `accept`
/// are values, not generic parameters, because the searches, sorts and closures below are
/// compiled again for each set of generic arguments.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub(super) fn plans_from<L: Layout>(
    sources: &Sources<L>,
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    greedy: bool,
    paying: Paying<L>,
    (check, check_all): (bool, bool),
    accept: Accept<'_, L>,
) -> Result<Plans<L>, Full> {
    sink.work.solver_runs += 1;
    // The search finds what pays the cost with {S} as generic mana, and `accepted` those of its
    // plans whose mana pays what the symbols ask of its sources.
    let mut snow = 0;
    // The same cost, where only mana of a color pays a symbol of it, and mana of snow sources pays
    // each of them too.
    let mut by_color = None;
    let mut cost = cost;
    if paying.asks_snow() {
        (cost, by_color) = super::snow::searched(sources, cost, paying);
        snow = sources.snow_needed();
    }
    let cost = cost;
    let failed = Cell::new(false);
    // See CR 118.3: "a permanent that's already tapped can't be tapped to pay a cost".
    let check_all = check_all || (check && paying.tap_cost.is_some());
    // Whether what made the mana may say that a plan does not pay.
    let by_source = sources.watched.is_some() || sources.is_limited();
    let remembers = sources.has_memory();
    let pool = sources.pool(s, player);
    let spends_all = paying.spends_all_made();
    let mut accepted = |p: PlanRef<'_, L>| {
        if spends_all
            && !super::remembered::from_lands::spends_all(sources, p, &pool, cost.total(0))
        {
            return false;
        }
        if by_source
            && !(sources.keeps_limit(p, cost.total(0), snow) && sources.pays_snow(p, cost.total(0)))
            || remembers && p.sequence.is_none() && !sources.keeps_generic(p.remembered, cost)
        {
            return false;
        }
        if !check_all && (!check || (sources.sacrificed(p) == 0 && !sources.untaps(p))) {
            return true;
        }
        if let Ok(allowed) = accept(sources, p) {
            allowed
        } else {
            failed.set(true);
            false
        }
    };
    let rich = t.can_either(Capability::PricedMana, Capability::ManaChanges);
    // A mandatory tap can distinguish plans with identical mana and sacrifices.
    let by_outcome = || !check_all && (!check || (!sources.has_consumed && !sources.has_untap));
    // A spell that reads the colors spent offers a plan for each set of colors: a greedy
    // payment takes the first of them, the most colors. Where what made the mana says which symbols
    // it pays, one plan is offered, and paying it spends as many colors as it can find.
    let colors = paying.reads_colors() && !sources.asks_matching();
    // One for a spell that counts mana by what made it weighs how much of that mana each plan
    // spends, and a greedy payment takes the first of them too.
    let watching = sources.watched.is_some();
    if greedy && !colors && !watching {
        let mut best: Option<((bool, u16, u16), Plan<L>)> = None;
        let mut weighed = 0;
        each_plan(cost, pool, sources, &mut |p| {
            // The fewest costly sources, then the fewest sacrificed.
            let (lethal, costly) = sources.price(PlanRef::plain(p));
            let key = (lethal, costly, sources.sacrificed(PlanRef::plain(p)));
            // A plan no better than the best cannot replace it: weigh it without `accepted`.
            let better = best.as_ref().is_none_or(|&(fewest, _)| key < fewest);
            if better && !accepted(PlanRef::plain(p)) {
                return true;
            }
            if better {
                best = Some((key, p.clone()));
            }
            weighed += 1;
            key != (false, 0, 0) && weighed < MOST_PLANS_WEIGHED
        })?;
        if failed.get() {
            return Err(Full::here());
        }
        let mut out = Plans::<L>::default();
        if let Some((_, p)) = best {
            out.entries.push(p)?;
        } else if rich {
            let mut ranked = RankedPlans::<L>::default();
            for cost in by_color.into_iter().chain(Some(cost)) {
                super::rich::plans(
                    s,
                    t,
                    sink,
                    (player, cost, exclude, paying),
                    (true, by_outcome()),
                    &mut accepted,
                    sources,
                    &mut ranked,
                )?;
            }
            out = ranked.into_plans();
            if out.entries.len() > 1 {
                exerted_last(sources, &mut out);
                while out.entries.len() > 1 {
                    out.entries.pop();
                }
            }
        }
        return (!failed.get()).then_some(out).ok_or(Full::here());
    }
    let max_outcomes = if !colors
        && !watching
        && pool == [L::Mana::ZERO; KINDS]
        && !sources.has_consumed
        && !sources.has_several()
        && sources.remembered().is_empty()
        && sources.extras.is_empty()
        && !sources.counts_riders()
    {
        Some(if sources.has_memory() && sources.has_rider() {
            2
        } else {
            1
        })
    } else {
        None
    };
    let rem_mana = max_outcomes.map(|_| {
        let unique: u64 = sources
            .classes()
            .iter()
            .filter(|c| !c.is_twin())
            .map(|c| u64::from(c.count()))
            .sum();
        // Heuristic upper bound on remaining single-mana sources; floors at 0.
        unique.saturating_sub(cost.total(0))
    });
    let mut later: Option<L::Queue<Later<L>, 32>> = None;
    let mut memo = super::rich::PaysMemo::default();
    let mut rate = |p: PlanRef<'_, L>| {
        let later = later.get_or_insert_with(|| {
            let mut l = later_costs(s, t, player);
            if let Some(rem) = rem_mana {
                l.retain(|item| item.cost.total(0) <= rem);
            }
            l
        });
        let slice = later.as_slice();
        let value = still_payable(sources, p, slice, &mut memo);
        let rating = Rating {
            value,
            saturated: value.1 == slice.len(),
        };
        if watching {
            let total = cost.total(0);
            if !sources.gains() {
                return rating.sparing(sources.counted(p, total), snow);
            }
            rating.counting(sources.counted(p, total), total)
        } else {
            rating
        }
    };
    let mut out = RankedPlans::<L>::default();
    let mut outcomes: L::Queue<u16, 64> = Default::default();
    let mut full = false;
    let mut weighed = 0;
    // Two searches: a payment that can spend no mana that remembers skips testing for it.
    if colors {
        full = offer_colors(
            cost,
            pool,
            sources,
            &mut out,
            &mut outcomes,
            &mut rate,
            &mut accepted,
        )?;
    } else if sources.has_memory() {
        each_plan(cost, pool, sources, &mut |p| {
            if accepted(PlanRef::plain(p)) {
                full |= offer::<L, true, false>(sources, &mut out, &mut outcomes, &mut rate, p);
                if max_outcomes == Some(out.plans().len()) && out.plain_ratings_saturated(&mut rate)
                {
                    return false;
                }
                weighed += 1;
            }
            !full && weighed < MOST_PLANS_WEIGHED
        })?;
    } else {
        each_plan(cost, pool, sources, &mut |p| {
            if accepted(PlanRef::plain(p)) {
                full |= offer::<L, false, false>(sources, &mut out, &mut outcomes, &mut rate, p);
                if max_outcomes == Some(out.plans().len()) && out.plain_ratings_saturated(&mut rate)
                {
                    return false;
                }
                weighed += 1;
            }
            !full && weighed < MOST_PLANS_WEIGHED
        })?;
    }
    if full || failed.get() {
        return Err(Full::here());
    }
    if rich {
        for cost in by_color.into_iter().chain(Some(cost)) {
            super::rich::plans(
                s,
                t,
                sink,
                (player, cost, exclude, paying),
                (false, by_outcome()),
                &mut accepted,
                sources,
                &mut out,
            )?;
        }
        if failed.get() {
            return Err(Full::here());
        }
    }
    // A plan is dominated only by one sacrificing fewer.
    let dominated = if sources.has_consumed && {
        let mut plans = out.plans().iter();
        plans.next().is_some_and(|first| {
            let count = sources.sacrificed(first);
            plans.any(|p| sources.sacrificed(p) != count)
        })
    } {
        out.rate_all(&mut rate);
        let mut dominated: L::Queue<bool, 64> = Default::default();
        for (p, rating) in out.rated() {
            let sacrificed = sources.sacrificed(p);
            dominated.push(out.rated().any(|(q, other)| {
                sources.sacrificed(q) < sacrificed && other.value >= rating.value
            }))?;
        }
        Some(dominated)
    } else {
        None
    };
    let mut kept = out.into_plans();
    if let Some(dominated) = dominated {
        let mut keep = dominated.iter();
        kept.entries.retain(|_| !*keep.next().expect("rated"));
    }
    if sources.costly.is_some() {
        drop_costlier(sources, &mut kept);
    }
    if remembers && sources.colored_entries() != 0 && !colors && !watching && !sources.has_rider() {
        super::colored::keep_most_spent(sources, &mut kept);
    }
    // Only a pool can leave mana floating that a source would make again: a source's own
    // leftover mana is `wasteful`'s.
    if kept.len() > 1 && pool.iter().any(|n| !n.is_zero()) {
        drop_floating_for_nothing(sources, &mut kept, cost.total(0));
    }
    let floating = |p: &Plan<L>| sum_mana(p.left);
    let sequences = &kept.sequences;
    if sources.has_memory() {
        // A rider first among plans alike but for it: the spell gets it at no cost but the
        // restricted mana.
        sorting::by_key(kept.entries.as_mut_slice(), |p| {
            let p = PlanRef::resolve(p, sequences);
            let rides = std::cmp::Reverse(sources.rides(p));
            (
                sources.sacrificed(p),
                floating(p.plan),
                p.left,
                rides,
                p.remembered,
            )
        });
    } else {
        sorting::by_key(kept.entries.as_mut_slice(), |p| {
            let sacrificed = sources.sacrificed(PlanRef::resolve(p, sequences));
            (sacrificed, floating(p), p.left)
        });
    }
    if sources.costly.is_some() {
        costliest_last(sources, &mut kept);
    }
    if kept.len() > 1 && super::rich::may_exert(&sources.extras) {
        exerted_last(sources, &mut kept);
    }
    if watching {
        // More of the mana the spell counts first, but no more sacrificed for it.
        let sequences = &kept.sequences;
        sorting::by_key(kept.entries.as_mut_slice(), |p| {
            let p = PlanRef::resolve(p, sequences);
            let counted = std::cmp::Reverse(sources.gained(p, cost.total(0)));
            (sources.price(p).0, sources.sacrificed(p), counted)
        });
    }
    if colors {
        // More colors first, which is what a player paying for converge mostly wants.
        let slice = kept.entries.as_mut_slice();
        sorting::by_key(slice, |p| {
            std::cmp::Reverse((p.colors & colors::COLORS).count_ones())
        });
    }
    while greedy && kept.entries.len() > 1 {
        kept.entries.pop();
    }
    if s.profile().taps_mana.contains(player) {
        let by_outcome = by_outcome();
        looking_ahead(
            s,
            t,
            player,
            cost,
            sources,
            &mut kept,
            by_outcome,
            &mut accepted,
        )?;
        if failed.get() {
            return Err(Full::here());
        }
    }
    Ok(kept)
}
