//! The filters that compare a permanent's stat with those of others: the greatest and the least.
//!
//! Implements: none. Reads the layer results for `combined`'s evaluator.

use core::cmp::Ordering;
use vellum_card::{Players, Stat};

use crate::filter::is_for;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// No card type is left out of the permanents that [`extreme`] compares.
pub(super) const NOTHING: vellum_card::Types = vellum_card::Types::NONE;

/// Whether the permanent in `slot` is one of `types` that one of `players`, as `you` names them,
/// controls, and no other such permanent has a greater `stat` ([`Filter::GreatestAmong`]). What
/// different players control is compared together. Out of line: only a game with such a card
/// comes here.
#[cold]
#[inline(never)]
pub(super) fn greatest_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (stat, types): (Stat, vellum_card::Types),
    (players, you): (&Players, Seat),
) -> bool {
    let compared = |slot: L::Slot| {
        s.object(slot).on_battlefield()
            && s.derived(slot).types.intersects(types)
            && is_for(players, s.controller(slot), you)
    };
    compared(slot) && {
        let value = s.filter_stat(t, slot, stat);
        (s.battlefield().iter())
            .all(|&other| !compared(other) || s.filter_stat(t, other, stat) <= value)
    }
}

/// Whether the permanent in `slot` is one of `types`, and none of the types `except`, whose `stat`
/// no other such permanent is `beyond`: greater, for [`Filter::Greatest`] and [`Filter::GreatestOfController`], or
/// less, for [`Filter::Least`] and [`Filter::LeastOfController`], by the layer results as they stand. With `controllers`,
/// only what its own controller controls is compared. A "dies" trigger asks before the creature moves (see [CR 603.10a]), so
/// it is still among the creatures it is compared with, as are those that die with it. Out of
/// line: only a game with such a card comes here.
///
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
#[cold]
#[inline(never)]
pub(super) fn extreme<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (stat, types, except): (Stat, vellum_card::Types, vellum_card::Types),
    beyond: Ordering,
    controllers: bool,
) -> bool {
    let compared = |slot: L::Slot| {
        s.object(slot).on_battlefield() && {
            let has = s.derived(slot).types;
            has.intersects(types) && !has.intersects(except)
        }
    };
    if !compared(slot) {
        return false;
    }
    let (controller, value) = (s.controller(slot), s.filter_stat(t, slot, stat));
    s.battlefield().iter().all(|&other| {
        !compared(other)
            || (controllers && s.controller(other) != controller)
            || s.filter_stat(t, other, stat).cmp(&value) != beyond
    })
}
