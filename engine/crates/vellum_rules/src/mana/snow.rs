//! Paying {S} with mana from snow sources.
//!
//! Implements: CR 107.4h
//!
//! [CR 107.4h](https://yawgatog.com/resources/magic-rules/#R1074h): "When used in a cost, the snow
//! mana symbol {S} represents a cost that can be paid with one mana of any type produced by a snow
//! source (see rule 106.3). Effects that reduce the amount of generic mana you pay don't affect {S}
//! costs."
//!
//! The mana of snow permanents is marked as it is made ([`super::remembered`]). The plan search
//! reads {S} as one generic mana ([`as_generic`]), and a payment takes only a plan that spends as
//! much marked mana as the cost has {S} symbols ([`super::sources::Sources::keeps_limit`]). That says
//! enough because `vellum_card`'s definition check allows {S} beside generic mana alone: beside {U},
//! one blue mana from a snow source would count for both symbols.
//!
//! A search that leaves out plans which tap a source they could do without asks whether enough snow
//! mana is left without it ([`super::sources::Sources::pays_snow`]): beside Sol Ring, a snow land is
//! needed for {1}{S}. The search in sequence ([`super::rich`]) leaves out no such plan, and goes on
//! adding sources to one that spends too little snow mana.
//!
//! A payment by hand spends one mana at a time, and a snow one pays an {S} first ([`spend`]).

use vellum_card::mana::SymbolCount;
use vellum_kernel::{Number as _, UnsignedNumber};

use super::KINDS;
use super::manual::{ManualOption, list, manual_step};
use super::pool::payable;
use super::remembered::{self, Paying};
use super::solver::{PlanRef, each_plan, plans_from};
use super::sources::Sources;
use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost};
use crate::decision::OPTIONS;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// `cost` with one generic mana for each {S}, and how many {S} symbols it has.
#[inline]
pub(super) fn as_generic<N: UnsignedNumber, S: SymbolCount>(
    cost: ManaCost<N, S>,
) -> (ManaCost<N, S>, u64) {
    let snow = cost.snow();
    if snow == 0 {
        return (cost, 0);
    }
    let mut plain = cost.with_snow(0);
    plain.generic = (plain.generic.checked_add(N::from(snow))).unwrap_or(N::MAX);
    (plain, snow.into())
}

/// Pays an {S} of `cost`, if it has one.
pub(super) fn pay_symbol<N, S: SymbolCount>(cost: &mut ManaCost<N, S>) -> bool {
    let snow = cost.snow();
    if snow > 0 {
        cost.hybrid = vellum_card::mana::HybridCounts::with_snow(cost.hybrid, snow - 1);
    }
    snow > 0
}

/// Whether `player` can pay `cost`, which has {S}, from `sources`, the scan for this payment: whether
/// it has a plan. A mana ability that takes another permanent for its cost is not counted, though
/// its mana could pay the generic part: its controller can activate it before they pay.
#[cold]
#[inline(never)]
pub(super) fn pays<L: Layout>(
    sources: &Sources<L>,
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    let (plain, snow) = as_generic(cost);
    if sources.most_counted() < snow {
        return Ok(false);
    }
    let total = plain.total(0);
    sources.need_snow(snow);
    let mut pays = false;
    each_plan(plain, sources.pool(s, player), sources, &mut |p| {
        pays = sources.keeps_limit(PlanRef::plain(p), total, snow)
            && sources.keeps_generic(p.remembered, plain);
        !pays
    })?;
    if pays || !t.can_either(Capability::PricedMana, Capability::ManaChanges) {
        return Ok(pays);
    }
    let plans = plans_from(
        sources,
        s,
        t,
        &mut Sink::off(),
        player,
        cost,
        exclude,
        true,
        paying,
        (false, false),
        &mut |_, _| Ok(true),
    )?;
    Ok(!plans.is_empty())
}

/// [`super::manual_options`] of a cost with {S}: the options after which the rest can be paid, each
/// tried on a copy of the state, since whether it can depends on what made the mana spent.
#[cold]
#[inline(never)]
pub(super) fn manual_options<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<L::Queue<ManualOption<L>, OPTIONS>, Full> {
    let none = Bitboard::EMPTY;
    let listed = list(s, t, player, remaining, exclude, paying, false, none)?;
    // The mana a source makes can stay in the pool to pay the price of another mana ability, where
    // there is one. An option of the pool's own mana that pays nothing changes nothing.
    let may_float = t.can_either(Capability::PricedMana, Capability::ManaChanges);
    let mut out: L::Queue<ManualOption<L>, OPTIONS> = Default::default();
    for &option in listed.as_slice() {
        let keeps = crate::coverage::without_recording(|| {
            let mut after = s.clone();
            let sink = &mut Sink::off();
            let (rest, paid) = manual_step::<L, N, S, true>(
                &mut after, t, sink, player, remaining, option, exclude, paying,
            )?;
            Ok((paid.is_some() || may_float && option.slot().is_some())
                && payable(&after, t, player, rest, exclude, paying)?)
        })?;
        if keeps {
            out.push(option)?;
        }
    }
    Ok(out)
}

/// Whether mana of `color` that a source just made stays in the pool: spending it toward
/// `remaining`, which has {S}, would pay nothing or leave the rest unpayable.
#[cold]
#[inline(never)]
pub(super) fn floats<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: ManaCost<N, S>,
    color: ManaColor,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    crate::coverage::without_recording(|| {
        let mut after = s.clone();
        let sink = &mut Sink::off();
        let made = usize::MAX;
        let (rest, paid) = spend(&mut after, t, sink, player, remaining, color, made, paying)?;
        Ok(paid.is_none() || !payable(&after, t, player, rest, exclude, paying)?)
    })
}

/// Spends one floating mana of `color` on `remaining`, which has {S}, and returns what is left to pay
/// with the color, or none where the mana can't pay any of it: mana of a snow source pays an {S},
/// and is spent before other mana of the color, which pays only generic mana. `made` is how many
/// restricted mana the pool held before a source was used, so that what that source made is spent.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn spend<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    mut remaining: ManaCost<N, S>,
    color: ManaColor,
    made: usize,
    paying: Paying<L>,
) -> Result<(ManaCost<N, S>, Option<ManaColor>), Full> {
    let restricted = s.player(player).remembered_mana();
    // The place of the restricted mana to spend, or none for mana of the pool's counts.
    let entry = if restricted.len() > made {
        Some(restricted.len() - 1)
    } else if paying.has_snow(s, player, color) {
        None
    } else {
        let accepted = remembered::accepted_entries(s, t, player, paying);
        let of_color = (accepted.iter())
            .filter(|&&(at, kind, _)| {
                usize::from(kind) == color.index()
                    && !super::colored::is_colored(t, restricted[usize::from(at)].restriction)
            })
            .map(|&(at, ..)| usize::from(at));
        let snow = of_color.clone().find(|&at| paying.is_snow(&restricted[at]));
        let counts: [L::Mana; KINDS] = paying.pool(s, player);
        if snow.is_none() && !counts[color.index()].is_zero() {
            None
        } else {
            let mut of_color = of_color;
            match snow.or_else(|| of_color.next()) {
                Some(at) => Some(at),
                None => return Ok((remaining, None)),
            }
        }
    };
    let snow = match entry {
        Some(at) => paying.is_snow(&restricted[at]),
        None => paying.has_snow(s, player, color),
    };
    if !snow && remaining.generic.is_zero() {
        return Ok((remaining, None));
    }
    match entry {
        Some(at) => {
            remembered::spend(s, t, player, at, paying)?;
        }
        None => remembered::spend_counted(s, t, player, color, L::Mana::ONE, &paying)?,
    }
    super::unspent::settle_unspent(s, t, sink)?;
    if snow {
        let paid = pay_symbol(&mut remaining);
        debug_assert!(paid, "a cost with a snow symbol");
    } else {
        remaining.generic -= N::ONE;
    }
    Ok((remaining, Some(color)))
}
