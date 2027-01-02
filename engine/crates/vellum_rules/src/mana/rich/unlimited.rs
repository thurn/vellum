//! Mana abilities a payment may activate any number of times, as "{1}: Add one mana of any
//! color." ([`crate::table::is_unlimited`]), and how often a payment has a use for one.
//!
//! Implements: none. Bounds the activations `mana::rich` searches.

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::UnsignedNumber;

use crate::card::ManaCost;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

use super::super::firsts::{FirstUse, Firsts};
use super::super::limits::ExhaustUse;
use super::super::sources::Sources;
use super::super::toll::Toll;
use super::super::units::symbol_kinds;
use super::super::{KINDS, Taps};
use super::Extra;
use super::extra::Priced;

/// Whether `extra` is an unlimited ability that makes no more mana than its price: it
/// exchanges mana for other kinds, and never adds to how much there is.
pub(in crate::mana) fn exchanges<L: Layout>(extra: &Extra<L>) -> bool {
    extra.unlimited
        && extra
            .activations
            .iter()
            .all(|a| a.doubles_unspent == 0 && a.total_mana() <= a.price.total(0))
}

/// How many symbols of `cost` ask for a kind of mana, rather than for any.
fn symbols(cost: ManaCost<impl UnsignedNumber, impl SymbolCount>) -> u64 {
    cost.symbols
        .iter()
        .map(|&n| Into::<u64>::into(n))
        .chain(cost.hybrid.pairs().map(|(_, n)| Into::<u64>::into(n)))
        .fold(0, u64::saturating_add)
}

/// The most activations of each of `extras` that a payment of `cost` has a use for, `None` where
/// none is unlimited.
///
/// - An ability that exchanges mana ([`exchanges`]) is useful only for a unit that then pays a
///   symbol of one kind: a unit that pays generic mana, or is left over, could be the mana that
///   paid the price instead. That symbol is one of the cost's, one of the price of an ability
///   with a limit, or one of the price of another exchange, whose own mana pays such a symbol
///   in turn. An ability that comes twice in one such chain is useless the second time, so there
///   are as many uses as symbols that end a chain, times the symbols of the widest exchange's
///   price for each exchange a chain can pass.
/// - One that takes only life, as "Pay 3 life: Add {R}.", adds mana each time, so all there is to
///   pay, the cost and the prices, bounds it.
#[inline]
fn most<L: Layout>(
    extras: &[Extra<L>],
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
) -> Option<(u64, u64)> {
    if !extras.iter().any(|e| e.unlimited) {
        return None;
    }
    let price = |e: &Extra<L>, of: &dyn Fn(ManaCost) -> u64| {
        e.activations.iter().map(|a| of(a.price)).max().unwrap_or(0)
    };
    let (mut ends, mut total) = (symbols(cost), cost.total(0));
    let (mut widest, mut dearest, mut passed) = (1u64, 0u64, 0u32);
    for e in extras {
        if exchanges(e) {
            widest = widest.max(price(e, &|p| symbols(p)));
            dearest = dearest.max(price(e, &|p| p.total(0)));
            passed += 1;
        }
        if !e.unlimited {
            let count = u64::from(e.count);
            ends = ends.saturating_add(count.saturating_mul(price(e, &|p| symbols(p))));
            total = total.saturating_add(count.saturating_mul(price(e, &|p| p.total(0))));
        }
    }
    let ends = ends.saturating_mul(widest.saturating_pow(passed.saturating_sub(1)));
    // Mana made for life may pay the prices of the exchanges, each as often as it has a use.
    let prices = ends.saturating_mul(dearest).saturating_mul(passed.into());
    Some((ends, total.saturating_add(prices)))
}

/// The members of each of `extras` a payment of `cost` may activate, at most: all of them, or
/// for an unlimited ability as many as [`most`] says.
pub(super) fn counts<L: Layout>(
    extras: &[Extra<L>],
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
) -> Taps<L> {
    let mut counts: Taps<L> = crate::layout::Table::filled(0);
    let most = most(extras, cost);
    for (i, e) in extras.iter().enumerate() {
        counts[i] = match most {
            Some((exchanged, _)) if exchanges(e) => at_most(e.count, exchanged),
            Some((_, added)) if e.unlimited => at_most(e.count, added),
            _ => e.count,
        };
    }
    counts
}

/// `used` with the activations of each unlimited ability that no payment of `cost` has a use for
/// counted as used too ([`counts`]), `None` where no ability is unlimited.
#[inline]
pub(super) fn cap<L: Layout>(
    extras: &[Extra<L>],
    used: &Taps<L>,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
) -> Option<Taps<L>> {
    if !extras.iter().any(|e| e.unlimited) {
        return None;
    }
    let counts = counts(extras, cost);
    let mut capped = used.clone();
    for (i, e) in extras.iter().enumerate() {
        capped[i] = capped[i].max(e.count - counts[i]);
    }
    Some(capped)
}

fn at_most(count: u8, most: u64) -> u8 {
    u8::try_from(most).map_or(count, |most| count.min(most))
}

/// How many symbols a payment's exchanges ([`exchanges`]) may make mana of each kind for: those
/// of its cost and of the prices of its mana abilities.
pub(super) struct Needs([u64; KINDS]);

impl Needs {
    pub(super) const NONE: Needs = Needs([0; KINDS]);

    pub(super) fn of<L: Layout>(
        extras: &[Extra<L>],
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    ) -> Self {
        let mut needs = [0u64; KINDS];
        add_symbols(&mut needs, cost, 1);
        let counts = counts(extras, cost);
        for (i, e) in extras.iter().enumerate() {
            let count = counts[i].into();
            let mut widest = [0u64; KINDS];
            for a in &e.activations {
                let mut price = [0u64; KINDS];
                add_symbols(&mut price, a.price, count);
                for (w, p) in widest.iter_mut().zip(price) {
                    *w = (*w).max(p);
                }
            }
            for (n, w) in needs.iter_mut().zip(widest) {
                *n = n.saturating_add(w);
            }
        }
        Needs(needs)
    }

    /// Whether some mana of the exchange `option` could still pay a symbol, beside exchanges that
    /// make `exchanged` of each kind. If not, its mana, or as much from another of them, pays
    /// generic mana or is left over, as the mana that paid its price could be, so a plan making
    /// it is wasteful.
    pub(super) fn has_use<M: UnsignedNumber>(
        &self,
        option: &Priced<M>,
        exchanged: [u64; KINDS],
    ) -> bool {
        (option.makes().iter().zip(exchanged).zip(self.0))
            .any(|((&makes, have), need)| makes > 0 && have < need)
    }
}

/// Adds to `needs` the symbols of `cost`, `times` over, a hybrid one to each of its kinds.
fn add_symbols(
    needs: &mut [u64; KINDS],
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    times: u64,
) {
    let mut add = |kinds: u8, n: u64| {
        for (k, need) in needs.iter_mut().enumerate() {
            if kinds & (1 << k) != 0 {
                *need = need.saturating_add(n.saturating_mul(times));
            }
        }
    };
    for (k, &n) in cost.symbols.iter().enumerate() {
        add(1 << k, n.into());
    }
    for (kinds, n) in cost.hybrid.pairs() {
        add(kinds, n);
    }
}

/// Whether the order of the activations `chosen` of `options` can change what they pay: not
/// where none is of an artifact while the first of the turn costs less, and each is an exchange whose price asks for no kind that another makes, since every price
/// is then as well paid with the mana there was before any of them.
pub(super) fn order_matters<M: UnsignedNumber>(options: &[Priced<M>], chosen: &[usize]) -> bool {
    let makes = chosen.iter().fold(0u8, |kinds, &i| {
        (0..KINDS)
            .filter(|&k| options[i].makes()[k] > 0)
            .fold(kinds, |kinds, k| kinds | 1 << k)
    });
    chosen.iter().any(|&i| {
        let price = options[i].price;
        !options[i].exchanges
            || options[i].doubles_unspent != 0
            || options[i].first != FirstUse::None
            || (symbol_kinds(price) | price.hybrid.colors()) & makes != 0
    })
}

/// Whether the activations `order` of `options` make an exhaust ability activated before again
/// only as the first exhaust ability of them all (see CR 702.177b).
pub(super) fn exhausts_in_order<M>(options: &[Priced<M>], order: &[usize]) -> bool {
    (order.iter())
        .map(|&i| options[i].exhaust)
        .filter(|&exhaust| exhaust != ExhaustUse::None)
        .skip(1)
        .all(|exhaust| exhaust == ExhaustUse::First)
}

/// Whether some order of the activations `chosen` of `options` could begin with one that has the
/// price of the first ability of an artifact this turn, or has one price whenever it is activated:
/// not where every one that could be the first is a later one's price.
pub(super) fn may_start<M>(firsts: Firsts, options: &[Priced<M>], chosen: &[usize]) -> bool {
    firsts != Firsts::Open
        || !chosen.iter().any(|&i| options[i].first.is_later())
        || (chosen.iter())
            .any(|&i| !options[i].first.is_later() && options[i].first != FirstUse::None)
}

/// Whether each of the activations `order` of `options` has the price it has at its place in that
/// order ([`Firsts::after`]).
pub(super) fn firsts_in_order<M>(firsts: Firsts, options: &[Priced<M>], order: &[usize]) -> bool {
    (order.iter())
        .try_fold(firsts, |firsts, &i| firsts.after(options[i].first))
        .is_some()
}

/// `chosen` without the artifacts of `options` that only tap for mana, and those. More mana never
/// makes a price unpayable, so an order makes all of these as soon as it may ([`with_taps`]), and
/// only the orders of the others are tried.
pub(super) fn set_taps_apart<M>(
    firsts: Firsts,
    options: &[Priced<M>],
    chosen: &[usize],
) -> (Vec<usize>, Vec<usize>) {
    if firsts == Firsts::Settled {
        return (chosen.to_vec(), Vec::new());
    }
    (chosen.iter()).partition(|&&i| {
        let option = &options[i];
        !(option.first.is_plain() && option.price.is_zero() && option.exhaust == ExhaustUse::None)
    })
}

/// `order` with `taps` put in ([`set_taps_apart`]): after the first ability of an artifact that
/// costs less for being that, or before everything where there is none.
pub(super) fn with_taps<'a, M>(
    options: &[Priced<M>],
    order: &'a [usize],
    taps: &[usize],
) -> std::borrow::Cow<'a, [usize]> {
    if taps.is_empty() {
        return order.into();
    }
    let first = order.iter().position(|&i| options[i].first.is_first());
    let mut whole = order.to_vec();
    let at = first.map_or(0, |first| first + 1);
    whole.splice(at..at, taps.iter().copied());
    whole.into()
}

/// Notes that the first ability of an artifact that a payment from `sources` activates may cost
/// less, and which extras have to be put in order for it ([`Extra::ordered`]).
#[cold]
#[inline(never)]
pub(in crate::mana) fn order_firsts<L: Layout>(sources: &mut Sources<L>) {
    let any = |e: &Extra<L>, is: fn(FirstUse) -> bool| e.activations.iter().any(|a| is(a.first));
    if !(sources.extras.iter()).any(|e| any(e, FirstUse::is_first)) {
        return;
    }
    sources.firsts = Firsts::Open;
    let has_consumed = sources.has_consumed;
    for e in &mut sources.extras {
        e.ordered |= any(e, |first| first != FirstUse::None);
        for a in &mut e.activations {
            if a.first.is_first() {
                let sacrifices = a.consumed || (has_consumed && !a.price.is_zero());
                a.first = FirstUse::First { sacrifices };
            }
        }
    }
}

/// Notes whether `sources` has an exhaust ability that may be activated again, and then which of
/// its extras have to wait for it ([`Extra::ordered`]).
#[inline]
pub(in crate::mana) fn order_exhausts<L: Layout>(sources: &mut Sources<L>) {
    let has =
        |e: &Extra<L>, is: fn(ExhaustUse) -> bool| e.activations.iter().any(|a| is(a.exhaust));
    if !(sources.extras.iter()).any(|e| has(e, |exhaust| exhaust == ExhaustUse::Again)) {
        return;
    }
    sources.reuses = true;
    for e in &mut sources.extras {
        e.ordered = has(e, |exhaust| exhaust != ExhaustUse::None);
    }
}

/// What the activations a search makes may take together: life, energy, and for a search that asks how
/// few exchanges pay ([`fewest_exchanges`]), exchanges. `u64::MAX` bounds nothing.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Budget {
    pub(super) life: u64,
    energy: u64,
    exchanges: u64,
    /// Whether an exhaust ability activated before may still be activated again.
    reuses: bool,
    /// Whether the first ability of an artifact this turn is still to be activated.
    firsts: Firsts,
}

impl Budget {
    pub(super) fn of<L: Layout>(sources: &Sources<L>) -> Self {
        Budget {
            life: sources.life.unwrap_or(u64::MAX),
            energy: sources.energy.unwrap_or(u64::MAX),
            exchanges: sources.exchanges.unwrap_or(u64::MAX),
            reuses: sources.reuses,
            firsts: sources.firsts,
        }
    }

    /// What is left after an activation whose cost takes `toll`, whose source then deals its player
    /// `damage` and which may be an exchange, `None` where the cost takes more than there is (see
    /// CR 119.4 and see CR 118.3). Damage is dealt however little life there is.
    pub(super) fn less(self, toll: Toll, damage: u16, exchange: bool) -> Option<Self> {
        let life = self.life.checked_sub(toll.life.into())?;
        Some(Budget {
            life: life.saturating_sub(damage.into()),
            energy: self.energy.checked_sub(toll.energy.into())?,
            exchanges: self.exchanges.checked_sub(exchange.into())?,
            ..self
        })
    }

    /// What is left after an activation that is `exhaust`, `None` where it would activate an
    /// exhaust ability again after another was activated (see CR 702.177b).
    pub(super) fn exhausting(self, exhaust: ExhaustUse) -> Option<Self> {
        match exhaust {
            ExhaustUse::None => Some(self),
            ExhaustUse::Again if !self.reuses => None,
            ExhaustUse::First | ExhaustUse::Again => Some(Budget {
                reuses: false,
                ..self
            }),
        }
    }

    /// What is left after an activation that is `first`, `None` where its price is another's
    /// ([`Firsts::after`]).
    pub(super) fn starting(self, first: FirstUse) -> Option<Self> {
        let firsts = self.firsts.after(first)?;
        Some(Budget { firsts, ..self })
    }
}

/// How `sources` may pay `cost`, which they can pay, with the fewest exchanges: a payment makes
/// no more, as each spends mana another source must make. Beside several abilities such as "{2}:
/// Add one mana of any color.", a cost of hybrid symbols could otherwise be paid through them in
/// more ways than can be tried.
pub(super) fn fewest_exchanges<L: Layout>(
    s: &State<L>,
    player: Seat,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    sources: &Sources<L>,
) -> Result<Budget, Full> {
    let budget = Budget::of(sources);
    // Where a payment changes an amount another source counts, whether so few pay is known only
    // once a plan has been tried.
    if !sources.extras.iter().any(exchanges) || super::recount::applies(sources) {
        return Ok(budget);
    }
    let mut limited = sources.clone();
    for few in 0..=u64::from(u8::MAX) {
        limited.exchanges = Some(few);
        if super::pays_as_counted(s, player, cost, &limited)? {
            return Ok(Budget {
                exchanges: few,
                ..budget
            });
        }
    }
    Ok(budget)
}

/// Rearranges `order` into the next greater permutation, as C++'s `next_permutation`: false,
/// leaving it sorted, after the greatest.
pub(super) fn next_permutation(order: &mut [usize]) -> bool {
    let Some(i) = order.windows(2).rposition(|w| w[0] < w[1]) else {
        order.reverse();
        return false;
    };
    let j = order
        .iter()
        .rposition(|&x| x > order[i])
        .expect("a greater element");
    order.swap(i, j);
    order[i + 1..].reverse();
    true
}
