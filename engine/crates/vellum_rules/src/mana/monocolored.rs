//! Paying a cost with monocolored hybrid symbols, such as {2/W}, as one of the costs without
//! hybrid symbols that it stands for.
//!
//! Implements: none. Turns such a cost into costs the rest of the payment solver reads.
//!
//! A cost keeps the choice of halves open until it is paid ([`Monocolored`]). A check of
//! whether it can be paid asks each of the costs it stands for ([`equivalents`]). A payment
//! picks one of them ([`plans`]) and asks the player nothing. See CR 601.2b.

use vellum_card::Monocolored;
use vellum_card::mana::{HybridCounts as _, SymbolCount};

use super::rich::plan_taps;
use super::solver::{PlanRef, Plans};
use super::sources::Sources;
use super::{Paying, colorless, colors, only_as};
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Table as _, UnsignedNumber};
use crate::state::State;
use crate::table::GameTable;

/// The plain costs that `cost` can be paid as: without monocolored symbols, the one with the
/// most colored mana first ([`Monocolored::ways`]), and each of those with the colored symbols
/// that colorless mana pays replaced by {C}, where the cost lets it ([`colorless::replaced`]), and
/// each {C} that colored mana pays by the colors that do ([`only_as::replaced`]). One that the numbers of the cost can't hold is
/// past what a player in this layout could pay, and is left out.
pub(super) fn equivalents<N: UnsignedNumber, S: SymbolCount>(
    cost: ManaCost<N, S>,
) -> impl Iterator<Item = ManaCost<N, S>> {
    let hybrid = cost.hybrid.with_monocolored(Monocolored::NONE);
    (cost.hybrid.monocolored().ways())
        .filter_map(move |(colored, generic)| {
            let mut as_paid = ManaCost { hybrid, ..cost };
            as_paid.generic = cost.generic.checked_add(N::from(generic))?;
            for (symbols, &more) in as_paid.symbols.iter_mut().zip(&colored) {
                *symbols = S::try_from((*symbols).into().checked_add(more.into())?).ok()?;
            }
            Some(as_paid)
        })
        .flat_map(colorless::replaced)
        .flat_map(only_as::replaced)
}

/// Whether some plain cost that `cost` can be paid as ([`ManaCost::has_other_ways`]) is one that
/// `pays` says yes to.
pub(super) fn any<N: UnsignedNumber, S: SymbolCount>(
    cost: ManaCost<N, S>,
    pays: &mut dyn FnMut(ManaCost<N, S>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    for as_paid in equivalents(cost) {
        if pays(as_paid)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Pays one unit of `kind` toward the monocolored symbols of `cost`: a symbol of its color,
/// or, once no other generic mana is owed, one mana of a symbol paid as {2}. Returns whether
/// it paid anything.
pub(super) fn pay_unit<N: UnsignedNumber, S: SymbolCount>(
    cost: &mut ManaCost<N, S>,
    kind: usize,
) -> bool {
    let symbols = cost.hybrid.monocolored();
    let (left, generic) = match symbols.paying_color(kind) {
        Some(paid) => paid,
        None if cost.generic.is_zero() && !symbols.is_empty() => symbols.paying_generic(1),
        None => return false,
    };
    cost.hybrid = cost.hybrid.with_monocolored(left);
    cost.generic += N::from(generic);
    true
}

/// `cost` with `mana` of its generic mana paid some other way, as by creatures tapped for
/// convoke: its generic mana first, then the {2} of its monocolored symbols.
#[cold]
#[inline(never)]
pub(crate) fn paying_generic<N: UnsignedNumber, S: SymbolCount>(
    mut cost: ManaCost<N, S>,
    mana: u64,
) -> ManaCost<N, S> {
    let plain = cost.generic.to_u64().min(mana);
    cost.generic -= N::try_from_u64(plain).expect("at most the generic mana of the cost");
    if mana > plain && cost.hybrid.has_monocolored() {
        let (left, generic) = cost.hybrid.monocolored().paying_generic(mana - plain);
        cost.hybrid = cost.hybrid.with_monocolored(left);
        cost.generic += N::from(generic);
    }
    cost
}

/// `cost`, of which `generic` is the generic mana with every increase, reduced by `less`
/// generic mana and then costing at least `floor` mana in all. A reduction past the generic mana lowers the
/// {2} of each monocolored symbol that is paid so, and no other half (see CR 118.7a).
#[cold]
#[inline(never)]
pub(crate) fn reduced<S: SymbolCount>(
    mut cost: ManaCost<u64, S>,
    generic: u64,
    less: u64,
    floor: u64,
) -> ManaCost<u64, S> {
    let (left, more) = (cost.hybrid.monocolored()).reduced(less.saturating_sub(generic));
    cost.hybrid = cost.hybrid.with_monocolored(Monocolored::NONE);
    cost.generic = generic.saturating_sub(less).saturating_add(more.into());
    let others = cost.total(0);
    if left.is_empty() {
        cost.generic += floor.saturating_sub(others);
    } else {
        cost.hybrid = (cost.hybrid).with_monocolored(left.at_least(floor.saturating_sub(others)));
    }
    cost
}

/// The generic mana `cost` can take from something other than mana: its generic mana, and the
/// {2} of each monocolored symbol.
#[inline]
pub(crate) fn most_generic(cost: ManaCost<impl UnsignedNumber, impl SymbolCount>) -> u64 {
    let generic = cost.generic.to_u64();
    if cost.hybrid.has_monocolored() {
        generic.saturating_add(cost.hybrid.monocolored().as_generic().into())
    } else {
        generic
    }
}

/// The plans `find` finds for `cost`. For a cost with monocolored symbols, or with colored
/// symbols that colorless mana may pay, those are the plans for one of the costs it can be paid as, which `cost` is set to: the cost whose plans use the
/// fewest sources, and of those the one that leaves the most colors to the player's untapped
/// sources. The choice asks the player nothing. Arena asks nothing either.
#[inline]
pub(crate) fn plans<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: &mut ManaCost<N, S>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    mut find: impl FnMut(ManaCost<N, S>) -> Result<Plans<L>, Full>,
) -> Result<Plans<L>, Full> {
    if cost.has_other_ways() {
        let ways = &mut equivalents(*cost);
        return cheapest(s, t, player, cost, ways, exclude, paying, &mut find);
    }
    find(*cost)
}

/// [`plans`] of a payment that may pay any of the costs `ways`, as one where mana of a color may be
/// spent as though it were mana of any color.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn plans_among<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: &mut ManaCost<N, S>,
    ways: &[ManaCost<N, S>],
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    find: &mut dyn FnMut(ManaCost<N, S>) -> Result<Plans<L>, Full>,
) -> Result<Plans<L>, Full> {
    if let [way] = ways
        && !way.has_other_ways()
    {
        *cost = *way;
        return find(*way);
    }
    let ways = &mut ways.iter().copied().flat_map(equivalents);
    cheapest(s, t, player, cost, ways, exclude, paying, find)
}

/// [`plans`] of a cost with symbols that can be paid several ways, the plain costs `ways`.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn cheapest<L: Layout, N: UnsignedNumber, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: &mut ManaCost<N, S>,
    ways: &mut dyn Iterator<Item = ManaCost<N, S>>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    find: &mut dyn FnMut(ManaCost<N, S>) -> Result<Plans<L>, Full>,
) -> Result<Plans<L>, Full> {
    let sources = Sources::of(s, t, player, exclude, paying)?;
    // With no floating mana and no source of several mana, each mana takes one source, so a
    // cost of more mana than one that is payable never uses fewer.
    let one_each = sources.pool(s, player).iter().all(|n| n.to_u64() == 0)
        && sources.extras.is_empty()
        && !sources.has_memory()
        && sources.classes().iter().all(|c| c.amount == 1);
    // The best plans so far, the cost they pay and what they use.
    let mut best = Plans::default();
    let mut paid: Option<((usize, u32), ManaCost<N, S>)> = None;
    for as_paid in ways {
        if one_each && matches!(&paid, Some((_, found)) if found.total(0) < as_paid.total(0)) {
            continue;
        }
        let plans = find(as_paid)?;
        let Some(uses) = plans.iter().map(|plan| uses(&sources, plan)).min() else {
            continue;
        };
        if paid.as_ref().is_none_or(|(fewest, _)| uses < *fewest) {
            paid = Some((uses, as_paid));
            best = plans;
        }
    }
    if let Some((_, as_paid)) = paid {
        *cost = as_paid;
    }
    Ok(best)
}

/// How many sources `plan` uses, then how many colors no source it leaves untapped makes: less
/// is better.
fn uses<L: Layout>(sources: &Sources<L>, plan: PlanRef<'_, L>) -> (usize, u32) {
    let taps = plan.taps.as_slice();
    let untapped = (sources.classes().iter().enumerate())
        .filter(|&(i, class)| {
            let twin = class.twin().map_or(0, |twin| taps[usize::from(twin)]);
            class.count() > taps[i].saturating_add(twin)
        })
        .fold(0, |kinds, (_, class)| kinds | class.kinds);
    (plan_taps(plan), (colors::COLORS & !untapped).count_ones())
}

#[cfg(test)]
mod tests {
    use super::{any, equivalents, pay_unit, paying_generic, reduced};
    use crate::card::{ManaCost, mana};

    const WHITE: usize = 0;
    const BLUE: usize = 1;

    fn total_left(cost: &str, units: &[usize]) -> ManaCost {
        let mut left = mana(cost);
        for &kind in units {
            assert!(pay_unit(&mut left, kind), "{left:?} takes mana of any kind");
        }
        left
    }

    #[test]
    fn a_symbol_is_its_color_or_two_generic_mana() {
        let costs: Vec<_> = equivalents(mana("{1}{2/W}{2/U}")).collect();
        let expected = ["{1}{W}{U}", "{3}{U}", "{3}{W}", "{5}"].map(mana);
        assert_eq!(costs.len(), 4);
        assert!(
            expected.iter().all(|cost| costs.contains(cost)),
            "{costs:?}"
        );
        assert_eq!(costs[0], expected[0]);
        assert!(any(mana("{2/W}"), &mut |cost| Ok(cost == mana("{2}"))).unwrap());
    }

    #[test]
    fn units_pay_a_symbol_by_its_color_or_by_any_two() {
        assert_eq!(total_left("{2/W}{2/W}", &[WHITE]), mana("{2/W}"));
        assert_eq!(total_left("{2/W}", &[BLUE, BLUE]), ManaCost::NONE);
        assert_eq!(total_left("{2/W}", &[BLUE, WHITE]), ManaCost::NONE);
        // Two blue mana are one symbol, whichever symbol that is, and white pays the other.
        assert_eq!(
            total_left("{2/W}{2/W}", &[BLUE, BLUE, WHITE]),
            ManaCost::NONE
        );
        assert_eq!(total_left("{2/W}{2/B}", &[BLUE, BLUE]).total(0), 1);
    }

    #[test]
    fn a_reduction_lowers_generic_mana_before_the_symbols_paid_with_it() {
        let cost = mana("{1}{2/W}{2/W}{2/W}").map_generic(u64::from);
        assert_eq!(
            reduced(cost, 1, 1, 0),
            mana("{2/W}{2/W}{2/W}").map_generic(u64::from)
        );
        let less = reduced(cost, 1, 2, 0);
        assert_eq!(
            (less.total(0), equivalents(less).last()),
            (3, Some(mana("{5}").map_generic(u64::from)))
        );
        assert_eq!(
            reduced(cost, 1, 9, 0),
            ManaCost::NONE.map_generic(u64::from)
        );
        assert_eq!(reduced(cost, 1, 9, 3), mana("{3}").map_generic(u64::from));
        // Trinisphere makes {G}{G} cost {1} more and {2}{G} no more.
        let two = reduced(mana("{2/G}{2/G}").map_generic(u64::from), 0, 0, 3);
        let costs: Vec<_> = equivalents(two).collect();
        assert_eq!(
            costs,
            ["{1}{G}{G}", "{2}{G}", "{4}"].map(|c| mana(c).map_generic(u64::from))
        );
    }

    #[test]
    fn a_creature_tapped_for_generic_mana_pays_half_a_symbol() {
        let left = paying_generic(mana("{1}{2/W}{2/W}"), 2);
        assert!(left.generic == 0 && left.hybrid.has_monocolored());
        assert_eq!(left.total(0), 2);
        assert_eq!(paying_generic(mana("{1}{2/W}"), 3), ManaCost::NONE);
    }
}
