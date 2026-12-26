//! The different values and the different kinds of counters among objects, which effects count.
//!
//! Implements: none. The cards that ask say what to count, and the terms' own rules (see CR 122.1
//! and CR 207.2c) say no more.

use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::State;

/// The number of different values among `objects`, as the different powers coven asks for (see
/// CR 207.2c) or the different names Field of the Dead counts: each value counted once, however
/// many of the objects have it. An object counts when no object before it in slot order has its
/// value, so the count is the same in any order, and it needs no list that could fill up.
pub(crate) fn different_values<L: Layout, P: PartialEq>(
    objects: Bitboard<L::Slot>,
    value: impl Fn(L::Slot) -> P,
) -> usize {
    let first = objects.filter(|a| !objects.any(|b| b < a && value(b) == value(a)));
    usize::try_from(first.count()).unwrap_or(usize::MAX)
}

/// The number of different kinds of counters on `objects` together, each counted once however
/// many of them have it (see [CR 122.1]): "Counters with the same name or description are
/// interchangeable."
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
#[cold]
#[inline(never)]
pub(crate) fn kinds_of_counters<L: Layout>(s: &State<L>, objects: Bitboard<L::Slot>) -> usize {
    (vellum_card::CounterKind::ALL.iter())
        .filter(|&&kind| objects.any(|slot| s.counters(slot).get(kind) > L::Count::default()))
        .count()
}
