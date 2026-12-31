//! The different values and the different kinds of counters among objects, which effects count.
//!
//! Implements: none. Counts that no rule defines: each card's text says what differs.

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
    usize::try_from(first.one_per_stack().count()).unwrap_or(usize::MAX)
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

/// The number of `objects` whose value equals that of at least one other of them: values
/// 2, 2, 2, 3, 4 give three, and no objects give none. Each token of a stack is an object, so
/// the tokens of one stack share their value with each other.
pub(crate) fn sharing_a_value<L: Layout, P: PartialEq>(
    s: &State<L>,
    objects: Bitboard<L::Slot>,
    value: impl Fn(L::Slot) -> P,
) -> usize {
    let shared = objects
        .filter(|a| s.multiplicity(a) > 1 || objects.any(|b| b != a && value(b) == value(a)));
    usize::try_from(s.each_token(shared).count()).unwrap_or(usize::MAX)
}
