//! How the sources of several mana that a plan taps share what the plan spends of them.
//!
//! Implements: none. Spreads the mana a plan spends over its sources.

use vellum_card::mana::{ManaColor, SymbolCount};
use vellum_kernel::UnsignedNumber;

use super::super::CLASSES;
use super::super::sources::{Class, Sources};
use super::super::units::Supply;
use super::Plan;
use crate::card::ManaCost;
use crate::layout::{Layout, Table};

/// How many units each tapped class spends under `plan`, and whether those units with `fixed`
/// ([`fixed_units`]) pay `cost`: all of a one-mana source's, and of the sources that make
/// several, `need` spread over them, at least one each. The first spread tried gives each such
/// class in order as much as it can. Where the sources of several mana make different kinds,
/// the spread decides what they pay: Mana Crypt's {C}{C} and a sacrificed Svyelunite Temple's
/// {U}{U} pay {1}{U}{U} only with both of the Temple's mana spent. There each spread is tried
/// in turn until one pays, and the first is kept where none does.
pub(in crate::mana) fn spent_by_class<L: Layout>(
    sources: &Sources<L>,
    plan: &Plan<L>,
    need: u32,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    fixed: Supply<L>,
) -> (L::Table<u32, CLASSES>, bool) {
    let classes = sources.classes();
    let mut spent: L::Table<u32, CLASSES> = Table::filled(0);
    let mut rest = need;
    // The kinds of the tapped sources of several mana, and whether they differ.
    let mut several = None;
    let mut mixed = false;
    for (i, c) in classes.iter().enumerate() {
        let taps = u32::from(plan.taps[i]);
        if c.amount == 1 {
            spent[i] = taps;
        } else if taps > 0 {
            spent[i] = taps;
            rest -= taps;
            mixed |= several.is_some_and(|k| k != c.kinds);
            several = Some(c.kinds);
        }
    }
    let first = spread(classes, plan, 0, rest, &mut spent, &mut |spent| {
        pays_with(classes, spent, cost, fixed)
    });
    // Sources of several mana that all make one kind pay the same however it is spread.
    if first || !mixed {
        return (spent, first);
    }
    let mut tried = spent.clone();
    let mut any = |spent: &L::Table<u32, CLASSES>| pays_with(classes, spent, cost, fixed);
    if spread_all(classes, plan, 0, rest, &mut tried, &mut any) {
        return (tried, true);
    }
    (spent, false)
}

/// Gives each tapped class of several mana from `i` on as much of `rest` as it can make, those
/// that make only colorless mana first, and says whether `fits` accepts the result. The spread
/// [`spent_by_class`] tries first. What is left floating is then colored mana where it can be,
/// which pays more costs: Sol Ring's {C}{C} and two Plains' worth of {W}{W} paying {2}{W} leave
/// {W} floating, not {C}.
fn spread<L: Layout>(
    classes: &[Class<L>],
    plan: &Plan<L>,
    i: usize,
    mut rest: u32,
    spent: &mut L::Table<u32, CLASSES>,
    fits: &mut dyn FnMut(&L::Table<u32, CLASSES>) -> bool,
) -> bool {
    let colorless = 1 << ManaColor::Colorless as usize;
    for only_colorless in [true, false] {
        for (j, c) in classes.iter().enumerate().skip(i) {
            if c.amount > 1 && plan.taps[j] > 0 && (c.kinds == colorless) == only_colorless {
                let room = u32::from(plan.taps[j]) * u32::from(c.amount - 1);
                let more = room.min(rest);
                spent[j] += more;
                rest -= more;
            }
        }
    }
    rest == 0 && fits(spent)
}

/// Tries every spread of `rest` over the tapped classes of several mana from `i` on, the most
/// to the earliest class first, until `fits` accepts one, which `spent` then holds.
fn spread_all<L: Layout>(
    classes: &[Class<L>],
    plan: &Plan<L>,
    i: usize,
    rest: u32,
    spent: &mut L::Table<u32, CLASSES>,
    fits: &mut dyn FnMut(&L::Table<u32, CLASSES>) -> bool,
) -> bool {
    let Some(j) = (i..classes.len()).find(|&j| classes[j].amount > 1 && plan.taps[j] > 0) else {
        return rest == 0 && fits(spent);
    };
    let room = u32::from(plan.taps[j]) * u32::from(classes[j].amount - 1);
    let base = u32::from(plan.taps[j]);
    for more in (0..=room.min(rest)).rev() {
        spent[j] = base + more;
        if spread_all(classes, plan, j + 1, rest - more, spent, fits) {
            return true;
        }
    }
    spent[j] = base;
    false
}

/// Whether `fixed` and the units the classes of several mana spend under `spent` pay `cost`.
fn pays_with<L: Layout>(
    classes: &[Class<L>],
    spent: &L::Table<u32, CLASSES>,
    cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    fixed: Supply<L>,
) -> bool {
    let mut units = fixed;
    for (c, &n) in classes.iter().zip(spent.iter()) {
        if c.amount > 1 {
            let n = u16::try_from(n).expect("at most a byte of taps times a byte of mana");
            units.add(c.kinds, n.into());
        }
    }
    units.pays(cost)
}
