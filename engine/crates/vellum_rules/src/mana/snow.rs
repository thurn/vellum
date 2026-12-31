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
//! reads {S} as one generic mana ([`relaxed`]), and a payment takes only a plan that spends as
//! much marked mana as the cost has {S} symbols ([`super::sources::Sources::pays_snow`]). That says
//! enough where every other symbol is generic mana. Beside {U}, one blue mana from a snow source
//! would count for both symbols, so there the plan's mana is matched to the symbols ([`needs`]).
//!
//! An effect may let mana from snow sources be spent as though it were mana of any color. The search
//! then reads the colored symbols as generic mana too, and the same matching says which plans pay
//! them (see CR 609.4b).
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
use super::colors::COLORS;
use super::manual::{ManualOption, list, manual_step};
use super::pool::{pay_unit, payable};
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

mod needs;
pub(super) use needs::{Mana, Needs, relaxed};

/// Readies `sources` for a search for plans that pay `cost`, for a payment that asks what made its mana.
/// Returns the cost that the search reads and, where mana of snow sources pays the symbols of any color,
/// another that the search in sequence reads first: there a source makes the kind of mana that the
/// search has a use for, so one that is not snow makes the color of a symbol only where the symbol
/// asks for it.
#[cold]
#[inline(never)]
#[allow(clippy::type_complexity)]
pub(super) fn searched<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    sources: &Sources<L>,
    cost: ManaCost<N, S>,
    paying: Paying<L>,
) -> (ManaCost<N, S>, Option<ManaCost<N, S>>) {
    let any_color = paying.snow_any_color();
    sources.need_snow(cost, any_color);
    let by_color = any_color.then(|| relaxed(cost, false));
    (relaxed(cost, any_color), by_color)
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
    if cost.has_other_ways() {
        return super::monocolored::any(cost, &mut |cost| {
            pays(sources, s, t, player, cost, exclude, paying)
        });
    }
    let snow = u64::from(cost.snow());
    if sources.most_counted() < snow {
        return Ok(false);
    }
    let plain = relaxed(cost, paying.snow_any_color());
    let total = plain.total(0);
    sources.need_snow(cost, paying.snow_any_color());
    let mut pays = false;
    each_plan(plain, sources.pool(s, player), sources, &mut |p| {
        let p = PlanRef::plain(p);
        pays = sources.keeps_limit(p, total, snow)
            && sources.pays_snow(p, total)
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
    // Snow mana of a type that no symbol names may pay a colored one.
    let as_searched = relaxed(remaining, paying.snow_any_color());
    let listed = list(s, t, player, as_searched, exclude, paying, false, none)?;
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
        let (rest, paid) = spend(
            &mut after, t, sink, player, remaining, color, made, exclude, paying,
        )?;
        Ok(paid.is_none() || !payable(&after, t, player, rest, exclude, paying)?)
    })
}

/// What may be left of `remaining` once one mana of `kind` pays part of it, `snow` if a snow source made
/// it: an {S} first, then the symbol such mana pays in any other payment, and then the symbols of other
/// colors where snow mana pays those too.
fn after_paying<N: UnsignedNumber, S: SymbolCount>(
    remaining: ManaCost<N, S>,
    kind: usize,
    snow: bool,
    any_color: bool,
) -> Vec<ManaCost<N, S>> {
    let mut left = Vec::new();
    let mut with_symbol = remaining;
    if snow && pay_symbol(&mut with_symbol) {
        left.push(with_symbol);
    }
    let others = (0..COLORS.count_ones() as usize).filter(|_| snow && any_color);
    for kind in std::iter::once(kind).chain(others) {
        // A unit says nothing of its source, so the {S} symbols are set aside.
        let mut rest = remaining.with_snow(0);
        if pay_unit(&mut rest, kind) {
            let rest = match remaining.snow() {
                0 => rest,
                n => rest.with_snow(n),
            };
            if !left.contains(&rest) {
                left.push(rest);
            }
        }
    }
    left
}

/// Spends one floating mana of `color` on `remaining`, of which what made the mana says which symbols
/// it pays, and returns what is left to pay with the color, or none where the mana can't pay any of it.
/// Mana of a snow source is spent before other mana of the color, and pays the first symbol that leaves
/// the rest payable ([`after_paying`]). `made` is how many
/// restricted mana the pool held before a source was used, so that what that source made is spent.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn spend<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: ManaCost<N, S>,
    color: ManaColor,
    made: usize,
    exclude: Bitboard<L::Slot>,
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
    let left = after_paying(remaining, color.index(), snow, paying.snow_any_color());
    let Some(&first) = left.first() else {
        return Ok((remaining, None));
    };
    match entry {
        Some(at) => {
            remembered::spend(s, t, player, at, paying)?;
        }
        None => remembered::spend_counted(s, t, player, color, L::Mana::ONE, &paying)?,
    }
    super::unspent::settle_unspent(s, t, sink)?;
    if left.len() > 1 {
        for &rest in &left {
            if payable(s, t, player, rest, exclude, paying)? {
                return Ok((rest, Some(color)));
            }
        }
    }
    Ok((first, Some(color)))
}

/// Whether `player` can pay `cost` for what `paying` is for, tapping any of `objects` rather than paying
/// one mana of the kinds `kinds` gives each ([`super::rich`]'s `pays_with_objects`). What an object pays
/// is no mana, so it pays no {S}. Sources that make their mana in sequence are not counted, so that the
/// answer may say no to a cost a payment could make, never yes to one it cannot.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn pays_with_objects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    objects: Bitboard<L::Slot>,
    kinds: &dyn Fn(L::Slot) -> u8,
) -> Result<bool, Full> {
    if cost.has_other_ways() {
        return super::monocolored::any(cost, &mut |cost| {
            pays_with_objects(s, t, player, cost, exclude, paying, objects, kinds)
        });
    }
    let needs = Needs::of(cost, paying.snow_any_color());
    let objects = objects & !exclude;
    let makers = Sources::of(s, t, player, exclude, paying)?.all_members() & objects;
    let makers = makers.one_per_stack().fold(Vec::new(), |mut all, slot| {
        if all.len() < BOTH_WAYS {
            all.push(slot);
        }
        all
    });
    let idle = makers
        .iter()
        .fold(objects, |idle, &slot| idle & !Bitboard::single(slot));
    for tapped in 0u32..1 << makers.len() {
        let of = |(i, _): &(usize, &L::Slot)| tapped & (1 << i) != 0;
        let taps = (makers.iter().enumerate())
            .filter(of)
            .fold(idle, |taps, (_, &slot)| taps | Bitboard::single(slot));
        let sources = Sources::of(s, t, player, exclude | taps, paying)?;
        let mut mana = sources.all_mana(s, player);
        let tapped = taps.one_per_stack().fold(Vec::new(), |mut all, slot| {
            all.push(Mana::spent(kinds(slot), false, 1));
            all
        });
        mana.extend(tapped);
        for m in &mut mana {
            m.least = 0;
        }
        if needs.paid_by(&mana) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The most objects that make mana [`pays_with_objects`] tries both as sources and in place of mana.
const BOTH_WAYS: usize = 6;

/// The mana floating in a player's pool, and how much of it came from snow sources where a payment
/// asks. Mana that a restriction or a card's text remembers is left out.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Floating {
    amounts: [u64; KINDS],
    /// How much of `amounts` is from snow sources.
    snow: [u64; KINDS],
}

impl Floating {
    pub(crate) fn of<L: Layout>(s: &State<L>, player: Seat, paying: &Paying<L>) -> Floating {
        let amounts = (s.player(player).mana().amounts()).map(UnsignedNumber::to_u64);
        let snow = std::array::from_fn(|kind| {
            let held = paying.snow_held(s, player, ManaColor::ALL[kind]);
            held.min(amounts[kind])
        });
        Floating { amounts, snow }
    }

    /// The same once one mana of `kind` is spent, on {S} if `on_snow`, or `None` with no mana that
    /// pays it. Another symbol takes snow mana only where there is no other of the kind.
    pub(crate) fn spending(mut self, kind: usize, on_snow: bool) -> Option<Floating> {
        let other = self.amounts[kind] - self.snow[kind];
        if on_snow || other == 0 {
            self.snow[kind] = self.snow[kind].checked_sub(1)?;
        }
        self.amounts[kind] -= 1;
        Some(self)
    }

    /// Whether some of this mana pays `cost`.
    pub(crate) fn pays(&self, cost: ManaCost<impl UnsignedNumber, impl SymbolCount>) -> bool {
        let of = |kind: usize, snow: bool, most: u64| Mana {
            kinds: 1 << kind,
            snow,
            most,
            least: 0,
        };
        let mana: Vec<Mana> = (0..KINDS)
            .flat_map(|kind| {
                let snow = self.snow[kind];
                [
                    of(kind, true, snow),
                    of(kind, false, self.amounts[kind] - snow),
                ]
            })
            .collect();
        super::monocolored::equivalents(cost).any(|cost| Needs::of(cost, false).paid_by(&mana))
    }
}
