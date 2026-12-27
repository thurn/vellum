//! A part of a cost paid with two cards that have the same name
//! ([`Measure::SameName`](vellum_card::Measure::SameName)), as "Discard two nonland cards with
//! the same name" is. Two objects have the same name if they have a name in common, so a split
//! card may pair by either of its two, and an object with no name pairs with none.
//!
//! Everything here is out of line and runs only for a cost with such a part.
//!
//! Implements: none. Counts the objects of a part the parent module declares.

use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether the objects in `a` and `b` have a name in common.
fn share<L: Layout>(s: &State<L>, t: &GameTable, a: L::Slot, b: L::Slot) -> bool {
    let b = s.copiable(b);
    (s.copiable(a).names(t).into_iter().flatten()).any(|name| b.has_name(t, name))
}

/// Whether another object of `able` has a name in common with the one in `slot`.
fn has_mate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    slot: L::Slot,
) -> bool {
    able.any(|other| other != slot && share(s, t, slot, other))
}

/// Whether two objects of `able` have the same name (see [CR 118.3]): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn payable<L: Layout>(s: &State<L>, t: &GameTable, able: Bitboard<L::Slot>) -> bool {
    able.any(|slot| has_mate(s, t, able, slot))
}

/// The objects of `able`, which leaves out `picked`, that may be picked next: first one that has
/// another to go with it, then one with the same name as that. So no first pick ends with the
/// cost half paid.
#[cold]
#[inline(never)]
pub(super) fn next<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if picked.is_empty() {
        return able.filter(|slot| has_mate(s, t, able, slot));
    }
    able.filter(|slot| !picked.any(|other| !share(s, t, slot, other)))
}
