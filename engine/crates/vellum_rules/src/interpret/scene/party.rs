//! A player's party and the different values among objects: two counts an effect may ask for.
//!
//! Implements: CR 700.8

use vellum_card::{Subtype, Types};

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The four creature types of a party, in the order of the masks [`party_size`] builds.
const PARTY: [Subtype; 4] = [
    Subtype::Cleric,
    Subtype::Rogue,
    Subtype::Warrior,
    Subtype::Wizard,
];

/// The number of creatures in `player`'s party ([CR 700.8]): "A player's party consists of up
/// to one Cleric creature that player controls, up to one Rogue creature they control, up to
/// one Warrior creature they control, and up to one Wizard creature they control." A creature
/// with several of those types fills one place, in the way that gives the largest party
/// ([CR 700.8b]): "If there are different ways to count such a creature that results in
/// different numbers of creatures in a player's party, it is counted in such a way to get the
/// highest result."
///
/// The largest party is the largest matching of the four types to distinct creatures, which
/// is four less the largest deficiency over the sets of types (Hall's theorem): for a set of
/// types, how many more types it has than creatures with any of them. Sixteen sets, counted
/// without allocating.
///
/// [CR 700.8]: https://yawgatog.com/resources/magic-rules/#R7008
/// [CR 700.8b]: https://yawgatog.com/resources/magic-rules/#R7008b
pub(crate) fn party_size<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u8 {
    // For each set of types, the creatures with any type of it, saturating at 4: a set never
    // has more than four types, so more creatures than that never change the deficiency.
    let mut covered = [0u8; 16];
    for &slot in s.battlefield() {
        if s.controller(slot) != player || !s.types(t, slot).contains(Types::CREATURE) {
            continue;
        }
        let mask = (PARTY.iter().zip(0..))
            .filter(|&(&subtype, _)| s.has_subtype(t, slot, subtype))
            .fold(0usize, |mask, (_, bit)| mask | 1 << bit);
        if mask == 0 {
            continue;
        }
        for (set, n) in covered.iter_mut().enumerate() {
            if set & mask != 0 {
                *n = (*n + 1).min(4);
            }
        }
    }
    let deficiency = (covered.iter().enumerate())
        .map(|(set, &n)| {
            u8::try_from(set.count_ones())
                .unwrap_or(4)
                .saturating_sub(n)
        })
        .max()
        .unwrap_or(0);
    4 - deficiency
}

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
