//! Sequence plan search for priced and multi-term mana abilities.
//!
//! A sequence activates its priced mana abilities in some order, each paying its price from the
//! pool as it then stands. The other sources it taps, the plain classes and the extras whose
//! abilities all lack a price ([`Free`]), make the same mana whenever they are activated, so a
//! sequence activates them all first. The search therefore branches only on which priced
//! activations a payment makes. For each choice, one [`Walk`] chooses the other sources for the
//! cost and the prices together, and [`PlanSearch::order`] finds the orders of the priced
//! activations whose prices the pool pays.
//!
//! Implements: none. Enumerates non-wasteful payment sequences for `mana::rich`.

use std::collections::BTreeSet;

use super::super::limits::ExhaustUse;
use super::super::units::symbol_kinds;
use super::colored::Spent;
use super::converted::Asked;
use super::extra::Priced;
use super::payability::exact_concrete_spend;
use super::prune::{
    Exerted, Spare, beyond_need, counters_removed, generic_only, is_wasteful_beside,
    is_wasteful_plan, most_needed, offers_nothing, only_wasteful, recolored_kinds,
    removes_too_many,
};
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::{Number as _, UnsignedNumber};

use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Table};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

use super::super::remembered::Paying;
use super::super::solver::{MOST_PLANS_WEIGHED, Plan, PlanRef, RankedPlans};
use super::super::sources::Sources;
use super::super::{KINDS, Taps};
mod by_source;

use super::walk::{Chosen, Free, Walk, WalkCost, is_free, restricted_units, unrestricted};
use super::waste::{Judged, Wastes};
use super::{Sequence, Step, each_pool_payment, pays_as_counted, recount, unlimited};

/// Adds to `out` the plans of a payment of `cost` by `player` with none of `exclude`, for what
/// `paying` is for, that activate the sources the classes of `sources` cannot say
/// (`Sources::extras`), each as [`super::super::plans_accepting`] offers a plan: kept only where
/// `accepted` takes it, and one for each outcome. Replacing a plan clears its cached score.
/// Under `greedy`, the first such plan alone, and only where `out` holds none. `by_outcome`
/// says that `accepted` takes or refuses a plan by its sources and outcome alone, whatever
/// order of activations it makes.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::mana) fn plans<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    _sink: &mut Sink<L>,
    (player, cost, _exclude, _paying): (
        Seat,
        ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
        Bitboard<L::Slot>,
        Paying<L>,
    ),
    (greedy, by_outcome): (bool, bool),
    accepted: &mut dyn FnMut(PlanRef<'_, L>) -> bool,
    sources: &Sources<L>,
    out: &mut RankedPlans<L>,
) -> Result<(), Full> {
    if sources.extras.is_empty() {
        return Ok(());
    }
    if greedy && !out.plans().is_empty() {
        return Ok(());
    }
    let init_pool = sources.pool(s, player);
    if offers_nothing(sources, init_pool, cost.total(0), out) {
        return Ok(());
    }
    // A source whose mana abilities make two amounts, as Ancient Tomb under Yavimaya, Cradle of
    // Growth taps for {G} or {C}{C}, is two classes, and the class of its larger amount keeps
    // the search from pruning by recolored mana (`prune::recolored_kinds`). The search taps it
    // for its smaller amount, as the source's single class once planned it, and taps the larger
    // only where that finds no plan and the plain path found none, so that every payable cost
    // has a plan.
    let alternatives = sources.has_alternatives();
    // More of the mana that the spell counts by what made it, then fewer permanents exerted, then
    // fewer counters removed, which don't come back as a tapped source does, then fewer taps.
    let total = cost.total(0);
    let weight = |p: PlanRef<'_, L>| {
        (
            std::cmp::Reverse(sources.gained(p, total)),
            super::exerts(&sources.extras, p.sequence),
            counters_removed(&sources.extras, p.sequence),
            plan_taps(p),
        )
    };
    let judged = Judged::new(sources);
    let mut search = |tap_alternatives: bool, out: &mut RankedPlans<L>| {
        run_search(
            s,
            t,
            player,
            cost,
            sources,
            (by_outcome, tap_alternatives, !out.plans().is_empty()),
            &mut |entry, sequence, (extra_used, known), full, stop| {
                // Whether the plan is wasteful costs far more to ask than the rest, so it is
                // asked last.
                let candidate = PlanRef {
                    plan: &entry,
                    sequence: Some(sequence),
                };
                let outcome = sources.outcome(candidate);
                let same = out
                    .plans()
                    .iter()
                    .enumerate()
                    .find(|&(_, q)| sources.outcome(q) == outcome);
                if same.is_some_and(|(_, q)| weight(candidate) >= weight(q)) {
                    return false;
                }
                // The counting waste test reads a counted source as it is before the payment.
                let wasteful = if let Some(known) = known {
                    Ok(known)
                } else if recount::applies(sources) {
                    recount::wasteful(s, t, player, sources, &entry, sequence, cost)
                } else {
                    is_wasteful_plan(
                        init_pool,
                        &judged,
                        &entry.taps,
                        extra_used,
                        entry.remembered,
                        cost,
                        &sequence.steps,
                    )
                };
                let Ok(wasteful) = wasteful else {
                    *full = true;
                    return false;
                };
                if wasteful || !accepted(candidate) {
                    return false;
                }
                // An exhaust mana ability is spent only where no plan that keeps it pays.
                if super::spends_limited(&sources.extras, Some(sequence))
                    && out
                        .plans()
                        .iter()
                        .any(|q| !super::spends_limited(&sources.extras, q.sequence))
                {
                    return false;
                }
                // A plan that exerts a permanent is taken only where no other pays.
                let exerts = super::exerts(&sources.extras, Some(sequence)) > 0;
                let sequence = std::mem::take(sequence);
                if let Some((pos, _)) = same {
                    out.replace_rich(pos, entry, sequence);
                } else if out.push_rich(entry, sequence).is_err() {
                    *full = true;
                    return false;
                } else if greedy && !exerts {
                    *stop = true;
                }
                true
            },
        )
    };
    search(!alternatives, out)?;
    if alternatives && out.plans().is_empty() {
        search(true, out)?;
    }
    Ok(())
}

/// Calls `on_plan` with each non-wasteful rich plan paying `cost` from `player`'s pool and
/// `sources`. Stops early if `on_plan` returns `false`. `by_outcome` says that `on_plan` judges a
/// plan by its sources and what it leaves, whatever order of activations it makes. `has_plan` says
/// the caller already has a plan to offer, so the search weighs a bounded number of others
/// ([`PlanSearch::enough`]). A caller asking whether any plan pays has none.
#[cold]
#[inline(never)]
pub(in crate::mana) fn each_plan<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    sources: &Sources<L>,
    (by_outcome, has_plan): (bool, bool),
    on_plan: &mut dyn FnMut(Plan<L>, Sequence<L::Mana>) -> bool,
) -> Result<(), Full> {
    let init_pool = sources.pool(s, player);
    let judged = Judged::new(sources);
    run_search(
        s,
        t,
        player,
        cost,
        sources,
        (by_outcome, true, has_plan),
        &mut |entry, sequence, (extra_used, known), full, stop| {
            let wasteful = known.map_or_else(
                || {
                    is_wasteful_plan(
                        init_pool,
                        &judged,
                        &entry.taps,
                        extra_used,
                        entry.remembered,
                        cost,
                        &sequence.steps,
                    )
                },
                Ok,
            );
            let Ok(wasteful) = wasteful else {
                *full = true;
                return false;
            };
            if (!wasteful || recount::applies(sources)) && !on_plan(entry, std::mem::take(sequence))
            {
                *stop = true;
            }
            !wasteful
        },
    )
}

/// Calls `on_plan` with the candidate plans paying `cost` from `player`'s pool and `sources`.
/// Under `by_outcome`, `on_plan` judges a candidate by what [`judged_key`] reads alone, so
/// only the first candidate of each key is offered (see [`PlanSearch::judged`]). `on_plan`
/// returns whether it kept the candidate, and `has_plan` says the caller already has a plan to
/// offer: with either, the search weighs a bounded number of others ([`PlanSearch::enough`]).
#[allow(clippy::too_many_arguments)]
fn run_search<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    sources: &Sources<L>,
    (by_outcome, tap_alternatives, has_plan): (bool, bool, bool),
    on_plan: OnPlan<'_, L>,
) -> Result<(), Full> {
    if sources.extras.is_empty() || !pays_as_counted(s, player, cost, sources)? {
        return Ok(());
    }
    let need = most_needed(sources, cost.total(0));
    let free = Free::of(sources, need)?;
    let init_pool = sources.pool(s, player);
    let mut options = Vec::new();
    let mut asked = None;
    for (ei, extra) in sources.extras.iter().enumerate() {
        if is_free(sources, ei) {
            continue;
        }
        for (ai, act) in extra.activations.iter().enumerate() {
            if beyond_need(act, need)
                || (act.x > 0
                    && !asked
                        .get_or_insert_with(|| Asked::of(&sources.extras, cost))
                        .uses(act))
            {
                continue;
            }
            act.each_made_split(&mut |made, restricted_made| {
                if act.x > 0
                    && !asked
                        .as_ref()
                        .is_some_and(|asked| asked.uses_made(act, &made))
                {
                    return Ok(true);
                }
                options.push(Priced {
                    extra: u16::try_from(ei).expect("fits u16"),
                    activation: ai,
                    price: act.price,
                    toll: act.toll,
                    damage: act.damage,
                    exchanges: unlimited::exchanges(extra),
                    exhaust: act.exhaust,
                    first: act.first,
                    exerts_to_ride: act.exerts && act.rider,
                    made,
                    restricted_made,
                    doubles_unspent: act.doubles_unspent,
                    doubles_multiplier: act.doubles_multiplier,
                });
                Ok(true)
            })?;
        }
    }
    let spare = Spare {
        recolored: recolored_kinds(sources, &free, init_pool, tap_alternatives),
        // A price with a colored symbol may need any kind of mana an option makes.
        needed: options
            .iter()
            .all(|o| generic_only(o.price))
            .then(|| symbol_kinds(cost) | cost.hybrid.colors()),
    };
    // An activation that makes no more than its price may still turn other mana into snow mana.
    let for_snow = sources.counts_for_snow();
    options.retain(|o| for_snow || !only_wasteful(o, sources, &spare));
    let recounts = recount::applies(sources);
    let needs = if options.iter().any(|o| o.exchanges) {
        let needs = unlimited::Needs::of(&sources.extras, cost);
        options.retain(|o| !o.exchanges || needs.has_use(o, [0; KINDS]));
        needs
    } else {
        unlimited::Needs::NONE
    };
    let wide_cost = cost
        .map_generic(vellum_kernel::UnsignedNumber::to_u64)
        .try_map_symbols()
        .expect("wide symbols fit");
    let wastes = (!for_snow)
        .then(|| Wastes::of(init_pool, wide_cost, sources, &options, recounts))
        .flatten();
    let mut ctx = PlanSearch {
        board: (s, t, player),
        recounts,
        init_pool,
        cost: wide_cost,
        sources,
        wastes: wastes.as_ref(),
        beside: Judged::new(sources),
        options,
        sequence: Sequence::default(),
        on_plan,
        tap_alternatives,
        full: false,
        stop: false,
        has_plan,
        weighed: 0,
        counts: unlimited::counts(&sources.extras, cost),
        needs,
        exchanged: [0; KINDS],
        judged: (by_outcome && !sources.has_memory() && !recounts && !for_snow).then(BTreeSet::new),
        key: Vec::new(),
    };
    let budget = unlimited::fewest_exchanges(s, player, cost, sources)?;
    ctx.search(&free, 0, &mut Table::filled(0), budget, &mut Vec::new());
    if ctx.full { Err(Full::here()) } else { Ok(()) }
}

/// What a search does with each candidate: the plan, its sequence, what it taps of the extras and
/// whether it is wasteful, if the search knows ([`Wastes::known`]), and whether the results are
/// full and whether to stop, which it sets. It says whether the candidate was accepted. A `dyn`
/// function, so that the search is compiled once for each layout.
type OnPlan<'a, L> = &'a mut dyn FnMut(
    Plan<L>,
    &mut Sequence<<L as Layout>::Mana>,
    (&Taps<L>, Option<bool>),
    &mut bool,
    &mut bool,
) -> bool;

#[allow(clippy::struct_excessive_bools)] // Each is one independent fact about the search.
struct PlanSearch<'a, L: Layout> {
    board: (&'a State<L>, &'a GameTable, Seat),
    /// Whether each candidate is tried on a copy of the board ([`recount::applies`]).
    recounts: bool,
    init_pool: [L::Mana; KINDS],
    cost: ManaCost<u64, u64>,
    sources: &'a Sources<L>,
    /// Which sets of sources are wasteful, where the search remembers it ([`Wastes::of`]).
    wastes: Option<&'a Wastes<'a, L>>,
    /// What the payments that [`Wastes`] says nothing of are judged beside.
    beside: Judged<'a, L>,
    /// Every activation of every extra with a priced ability, for each thing it can make.
    options: Vec<Priced<L::Mana>>,
    // The callback takes this sequence only when it accepts the candidate. The next
    // candidate can reuse the allocations of a rejected sequence.
    sequence: Sequence<L::Mana>,
    on_plan: OnPlan<'a, L>,
    /// Whether the walk may tap a class of a source's larger amount ([`Walk::new`]).
    tap_alternatives: bool,
    /// The most activations of each extra the payment has a use for ([`unlimited::counts`]).
    counts: Taps<L>,
    /// The symbols the mana of an exchange may pay, and how much mana of each kind the chosen
    /// exchanges make.
    needs: unlimited::Needs,
    exchanged: [u64; KINDS],
    full: bool,
    stop: bool,
    /// Whether there is a plan to offer, the caller's or one of this search.
    has_plan: bool,
    /// How many payments the search has weighed for the current priced activations.
    weighed: u32,
    /// The keys ([`judged_key`]) of the candidates of the current priced activations already
    /// offered to `on_plan`, where it judges each by its key alone: with no mana that
    /// remembers, a candidate's outcome ([`Sources::outcome`]) reads only the sources it taps,
    /// the activations it makes and the mana it leaves, as whether it is wasteful
    /// ([`is_wasteful`]) and how many sources it taps do. A later candidate of a judged key is
    /// one `on_plan` would refuse as the same outcome tapping no fewer sources, or as wasteful,
    /// or would have stopped the search before. With Yavimaya, Cradle of Growth making every
    /// land a Forest, each order of activations and each choice of colors for the same lands
    /// is a candidate, nearly all of them of keys already judged. `None` where `on_plan` must
    /// see every candidate.
    judged: Option<BTreeSet<Vec<u64>>>,
    /// The key being built, kept to reuse its allocation.
    key: Vec<u64>,
}

/// Writes to `key` what decides how [`PlanSearch::judged`]'s `on_plan` judges a candidate made
/// from what `ch` chose and leaving `left` in the pool: the sources it taps, the remembered mana
/// and free activations it uses, and the mana left. The priced activations are the search's
/// current ones, the same for every key it compares, and so are the extras the walk began
/// from, so the free activations say which extras a candidate uses. The taps are packed eight
/// to a word: words compare one at a time, where bytes would compare through `memcmp`, which
/// musl runs a byte at a time.
fn judged_key<L: Layout>(key: &mut Vec<u64>, ch: &Chosen<L>, left: &[L::Mana; KINDS]) {
    key.clear();
    for taps in ch.taps.as_slice().chunks(8) {
        key.push(
            taps.iter()
                .rev()
                .fold(0, |word, &n| word << 8 | u64::from(n)),
        );
    }
    key.push(u64::from(ch.rem_used));
    key.extend(left.iter().map(|n| n.to_u64()));
    // The steps last: the parts before have the same length in every key of one search.
    for step in &ch.steps {
        let activation = u64::try_from(step.activation).expect("a source has few mana abilities");
        key.push(u64::from(step.extra) << 32 | activation);
    }
}

impl<L: Layout> PlanSearch<'_, L> {
    fn done(&self) -> bool {
        self.stop || self.full
    }

    /// Whether to weigh no more payments with the current priced activations: there is a plan
    /// to offer, and [`MOST_PLANS_WEIGHED`] were weighed. The ways to choose lands and their
    /// colors grow exponentially, and nearly all repeat an outcome already offered: with two
    /// Mystic Gates and Cabal Coffers beside a dozen lands under Urborg, Tomb of Yawgmoth,
    /// listing the plans of the costs in a hand took seconds at every decision. Each set of
    /// priced activations has its own limit, so one with many payments hides no other's.
    fn enough(&self) -> bool {
        self.has_plan && self.weighed >= MOST_PLANS_WEIGHED
    }

    /// Plans for the priced activations `chosen`, indices into `options` in order, and for
    /// each way of adding more of `options` from `from` onward. `used` counts the members of
    /// each extra `chosen` activates, and `budget` is what is left for more.
    fn search(
        &mut self,
        free: &[Free<L::Mana>],
        from: usize,
        used: &mut Taps<L>,
        budget: unlimited::Budget,
        chosen: &mut Vec<usize>,
    ) {
        self.finish(free, used, chosen);
        for i in from..self.options.len() {
            if self.done() {
                return;
            }
            let ei = usize::from(self.options[i].extra);
            if used[ei] >= self.counts[ei] {
                continue;
            }
            let option = &self.options[i];
            let Some(mut budget) = budget.less(option.toll, option.damage, option.exchanges) else {
                continue;
            };
            // One exhaust ability at most is activated again. The order that puts it before the
            // others is chosen once all are ([`unlimited::exhausts_in_order`]).
            if option.exhaust == ExhaustUse::Again {
                let Some(left) = budget.exhausting(option.exhaust) else {
                    continue;
                };
                budget = left;
            }
            // So is the one that is the first ability of an artifact this turn.
            if option.first.is_first() {
                let Some(left) = budget.starting(option.first) else {
                    continue;
                };
                budget = left;
            }
            let exchanged = self.exchanged;
            if self.options[i].exchanges {
                if !self.needs.has_use(&self.options[i], exchanged) {
                    continue;
                }
                self.options[i].add_made(&mut self.exchanged);
            }
            used[ei] += 1;
            chosen.push(i);
            // Activations that are already wasteful lead only to wasteful plans: more sources
            // never make one less so.
            let taps: Taps<L> = Table::filled(0);
            let exerted = (chosen.iter().map(|&i| &self.options[i]))
                .find(|o| o.exerts_to_ride)
                .map(|o| Exerted {
                    extra: o.extra,
                    price: o.price,
                    restricted_made: o.restricted_made,
                });
            let pool = self.init_pool;
            let wasteful = if let Some(wastes) = self.wastes {
                Ok(wastes.all_wasteful(&taps, used, 0))
            } else {
                let exerts = chosen.iter().any(|&i| {
                    let o = &self.options[i];
                    self.sources.extras[usize::from(o.extra)].activations[o.activation].exerts
                });
                let sources = self.beside.beside(exerts);
                is_wasteful_beside(pool, sources, &taps, used, 0, self.cost, exerted)
            };
            match wasteful {
                Ok(wasteful) if !wasteful || self.recounts => {
                    self.search(free, i, used, budget, chosen);
                }
                Ok(_) => {}
                Err(_) => self.full = true,
            }
            chosen.pop();
            used[ei] -= 1;
            self.exchanged = exchanged;
        }
    }

    /// Offers the plans that make the priced activations `chosen` and tap other sources.
    fn finish(&mut self, free: &[Free<L::Mana>], used: &Taps<L>, chosen: &[usize]) {
        // With no priced activation chosen and no free extra to tap, every payment the walk
        // finds is a plain one, which the plain path already offered: skip the walk.
        if chosen.is_empty() && free.is_empty() {
            return;
        }
        // No artifact's ability is the first of the turn at the price of a later one.
        let firsts = self.sources.firsts;
        if !unlimited::may_start(firsts, &self.options, chosen) {
            return;
        }
        if let Some(judged) = &mut self.judged {
            judged.clear();
        }
        let mut walk_cost = WalkCost::new(self.cost);
        let mut pool = self.init_pool;
        // The mana a candidate spends, on the cost and the prices, less what the priced
        // activations make that may be spent on either.
        let mut spends = i128::from(self.cost.total(0));
        for &i in chosen {
            let option = self.options[i];
            let made = (option.makes().iter()).fold(0u64, |sum, &m| sum.saturating_add(m));
            if option.doubles_unspent != 0 {
                walk_cost.add_doubler(
                    option.price,
                    made,
                    option.doubles_unspent,
                    option.doubles_multiplier,
                );
            } else {
                walk_cost.add_price(option.price, made);
            }
            spends += i128::from(option.price.total(0));
            spends -= option
                .made
                .iter()
                .map(|m| i128::from(m.to_u64()))
                .sum::<i128>();
            for (p, (&m, &rm)) in pool
                .iter_mut()
                .zip(option.made.iter().zip(&option.restricted_made))
            {
                // More mana of one kind than the layout holds: the game goes on in a larger one.
                let Some(sum) = p.checked_add(m).and_then(|s| s.checked_add(rm)) else {
                    self.full = true;
                    return;
                };
                *p = sum;
            }
        }
        self.weighed = 0;
        let (sources, wastes) = (self.sources, self.wastes);
        let walk = Walk::new(
            walk_cost,
            pool,
            sources,
            free,
            self.tap_alternatives,
            wastes,
        );
        walk.each(used.clone(), &mut |ch, pool| {
            if chosen.is_empty() && ch.steps.is_empty() {
                // A payment with no extra activation is the plain path's plan. One for {S} may
                // still lack snow mana that more sources make.
                return (!sources.counts_for_snow()).then_some(true);
            }
            self.weighed += 1;
            if self.enough() {
                return Some(false);
            }
            if self.only_judged(ch, spends) {
                return Some(true);
            }
            let paid = if chosen.is_empty() {
                self.pay_cost(ch, pool, [0; KINDS], &ch.steps)
            } else {
                let (mut order, taps) = unlimited::set_taps_apart(firsts, &self.options, chosen);
                let mut paid = false;
                loop {
                    let whole = unlimited::with_taps(&self.options, &order, &taps);
                    if unlimited::exhausts_in_order(&self.options, &whole)
                        && unlimited::firsts_in_order(firsts, &self.options, &whole)
                    {
                        paid |= self.order(ch, &whole);
                    }
                    if self.done()
                        || self.enough()
                        || !unlimited::order_matters(&self.options, chosen)
                        || !unlimited::next_permutation(&mut order)
                    {
                        break;
                    }
                }
                paid
            };
            paid.then_some(!self.done())
        });
    }

    /// Whether the walk may treat what `ch` chose as paying without trying any order of
    /// activations: its candidates leave no mana, since its sources make exactly the `spends`
    /// the cost and prices take, and a candidate of the same key, tapping the same sources for
    /// other colors, was already judged, so they would all be refused as that one's outcome.
    /// If no order pays with these colors, the walk would go on to add sources, but each plan
    /// it found that way would tap more than those of the judged candidate, which pay, and so
    /// would be wasteful ([`is_wasteful`]): more sources never make a cost unpayable.
    fn only_judged(&mut self, ch: &Chosen<L>, spends: i128) -> bool {
        let Some(judged) = &self.judged else {
            return false;
        };
        let Some(pool) = unrestricted(self.init_pool, self.sources, ch) else {
            return false;
        };
        if pool.iter().map(|m| i128::from(m.to_u64())).sum::<i128>() != spends {
            return false;
        }
        judged_key(&mut self.key, ch, &[L::Mana::ZERO; KINDS]);
        judged.contains(self.key.as_slice())
    }

    /// Offers the plans that tap what `ch` chose and then make the priced activations `order`
    /// in that order, for each way of paying their prices from the pool; whether there is one.
    fn order(&mut self, ch: &Chosen<L>, order: &[usize]) -> bool {
        let Some(pool) = unrestricted(self.init_pool, self.sources, ch) else {
            self.full = true;
            return false;
        };
        let mut steps = ch.steps.clone();
        let mut paid = false;
        let mut seen = BTreeSet::new();
        self.pay_prices(
            ch, order, pool, [0; KINDS], &mut steps, &mut paid, &mut seen,
        );
        paid
    }

    #[allow(clippy::too_many_arguments)]
    fn pay_prices(
        &mut self,
        ch: &Chosen<L>,
        order: &[usize],
        pool: [L::Mana; KINDS],
        extra_restricted: [u32; KINDS],
        steps: &mut Vec<Step<L::Mana>>,
        paid: &mut bool,
        seen: &mut BTreeSet<(usize, [L::Mana; KINDS])>,
    ) {
        let Some((&first, rest)) = order.split_first() else {
            *paid |= self.pay_cost(ch, pool, extra_restricted, steps);
            return;
        };
        // Two ways of paying the earlier prices that leave the same mana go on alike. One
        // activation is paid from one pool alone. What the activations make for the cost alone is
        // the same however their prices are paid.
        if steps.len() > ch.steps.len() && !seen.insert((order.len(), pool)) {
            return;
        }
        let option = self.options[first];
        let act = &self.sources.extras[usize::from(option.extra)].activations[option.activation];
        let restricted_pool = if option.doubles_unspent != 0 {
            let (s, _, player) = self.board;
            let mut held = [0u64; KINDS];
            for entry in s.player(player).remembered_mana() {
                held[entry.color.index()] += 1;
            }
            for &(ci, color) in &ch.plain {
                let c = &self.sources.classes()[usize::from(ci)];
                if c.is_restricted() {
                    held[usize::from(color)] += u64::from(c.amount);
                }
            }
            for (k, &n) in extra_restricted.iter().enumerate() {
                held[k] += u64::from(n);
            }
            held
        } else {
            [0u64; KINDS]
        };
        let payments = each_pool_payment(pool, option.price, &mut |price_spend, left| {
            let made = act.doubled_made(left, restricted_pool, option.made)?;
            let mut after = left;
            for (p, &m) in after.iter_mut().zip(&made) {
                *p = p.checked_add(m).ok_or(Full::here())?;
            }
            let mut next_res = extra_restricted;
            for (r, &m) in next_res.iter_mut().zip(&option.restricted_made) {
                *r = r.checked_add(m.to_u32_saturating()).ok_or(Full::here())?;
            }
            steps.push(Step {
                extra: option.extra,
                activation: option.activation,
                price_spend,
                made,
                restricted_made: option.restricted_made,
            });
            self.pay_prices(ch, rest, after, next_res, steps, paid, seen);
            steps.pop();
            Ok(!self.done() && !self.enough())
        });
        self.full |= payments.is_err();
    }

    fn pay_cost(
        &mut self,
        ch: &Chosen<L>,
        pool: [L::Mana; KINDS],
        extra_restricted: [u32; KINDS],
        steps: &[Step<L::Mana>],
    ) -> bool {
        self.weighed += 1;
        let spent = if self.sources.has_memory() {
            let mut units = restricted_units(self.sources, ch, &extra_restricted);
            for (k, &n) in pool.iter().enumerate() {
                units.add(1 << k, n.to_i64());
            }
            if !units.pays(self.cost) {
                return false;
            }
            Spent::of(self.sources, ch, pool, &extra_restricted, steps, self.cost)
        } else {
            Ok(Some(Spent::none(self.cost)))
        };
        self.full |= spent.is_err();
        let Ok(Some(spent)) = spent else {
            return false;
        };
        let (rest, restricted_spend) = (spent.rest, spent.restricted);
        self.sequence.colored_spend = spent.colored;
        if self.sources.counts_for_snow()
            && let Some(paid) = self.pay_by_source(ch, pool, steps, rest, restricted_spend)
        {
            return paid;
        }
        let Some(final_spend) = exact_concrete_spend::<L::Mana>(pool, rest) else {
            return false;
        };
        self.offer_spend(ch, pool, steps, rest, final_spend, restricted_spend)
    }

    /// Offers the plan that spends `final_spend` of `pool` on `rest`, the cost but for what the
    /// restricted mana `restricted_spend` pays; whether it pays the cost.
    fn offer_spend(
        &mut self,
        ch: &Chosen<L>,
        pool: [L::Mana; KINDS],
        steps: &[Step<L::Mana>],
        rest: ManaCost<impl UnsignedNumber, impl SymbolCount>,
        final_spend: [L::Mana; KINDS],
        restricted_spend: [u32; KINDS],
    ) -> bool {
        let mut left = pool;
        for (l, &s) in left.iter_mut().zip(&final_spend) {
            *l -= s;
        }
        if removes_too_many(self.sources, steps, (&pool, &left), &restricted_spend) {
            return true;
        }
        if let Some(judged) = &mut self.judged {
            judged_key(&mut self.key, ch, &left);
            if judged.contains(self.key.as_slice()) {
                return true;
            }
            judged.insert(self.key.clone());
        }
        let mut found = Plan {
            spend: [L::Mana::ZERO; KINDS],
            taps: ch.taps.clone(),
            left,
            remembered: ch.rem_used,
            colors: 0,
            sequence: None,
        };
        self.sequence.plain.clone_from(&ch.plain);
        self.sequence.steps.clear();
        self.sequence.steps.extend_from_slice(steps);
        self.sequence.final_spend = final_spend;
        self.sequence.restricted_spend = restricted_spend;
        if self.recounts {
            let (s, t, player) = self.board;
            match recount::settle(
                s,
                t,
                player,
                self.sources,
                &mut found,
                &mut self.sequence,
                rest,
            ) {
                Ok(true) => {}
                Ok(false) => return false,
                Err(_) => {
                    self.full = true;
                    return false;
                }
            }
        }
        let candidate = PlanRef {
            plan: &found,
            sequence: Some(&self.sequence),
        };
        if !self.sources.pays_snow(candidate, self.cost.total(0)) {
            return false;
        }
        // The walk began from the members the priced activations use.
        self.has_plan |= (self.on_plan)(
            found,
            &mut self.sequence,
            (
                &ch.extra_used,
                self.wastes
                    .and_then(|w| w.known(&ch.taps, &ch.extra_used, ch.rem_used)),
            ),
            &mut self.full,
            &mut self.stop,
        );
        true
    }
}

/// Total number of sources a plan taps (plain sources plus rich steps).
pub(in crate::mana) fn plan_taps<L: Layout>(plan: PlanRef<'_, L>) -> usize {
    let base: usize = plan.taps.as_slice().iter().map(|&n| usize::from(n)).sum();
    let extra = plan.sequence.map_or(0, |seq| seq.steps.len());
    base + extra
}
