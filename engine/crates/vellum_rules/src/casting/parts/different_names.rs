//! A part of a cost paid with a number of permanents that all have different names
//! ([`Measure::DifferentNames`](vellum_card::Measure::DifferentNames)), as "Sacrifice three artifact
//! tokens with different names" is. Two permanents are compared as targets "with different names"
//! are ([`differ`]).
//!
//! Everything here is out of line and runs only for a cost with such a part.
//!
//! Implements: none. Counts the objects of a part the parent module declares.

use vellum_card::Quality;

use crate::bitboard::Bitboard;
use crate::casting::targets::different::differ;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The permanents of `able` that differ in name from the one in `slot`, which leaves out that one
/// itself. A permanent with no name differs from none.
fn beside<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    able.filter(|other| other != slot && differ(s, t, Quality::Name, slot, other))
}

/// Whether `n` permanents of `able`, for `n` of 2 or more, all differ in name from each other
/// (see [CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
/// fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    n: u8,
) -> bool {
    let named = able.filter(|slot| !s.copiable(slot).name(t).is_empty());
    enough(s, t, named, n)
}

/// Whether `n` of `able`, which all have names, differ from each other. Where each has one name,
/// taking any of them leaves out only those that share it, so the first settles it. A permanent
/// with two names may stand in the way of two others, so then each is tried.
fn enough<L: Layout>(s: &State<L>, t: &GameTable, able: Bitboard<L::Slot>, n: u8) -> bool {
    let Some(rest) = n.checked_sub(1) else {
        return true;
    };
    let Some(first) = able.min(|slot| slot) else {
        return false;
    };
    let then = |slot| enough(s, t, beside(s, t, able, slot), rest);
    then(first) || (able.any(|slot| s.copiable(slot).names(t)[1].is_some()) && able.any(then))
}

/// The permanents of `able` that may be picked next, with `picked` taken already and `left` still
/// to pick, this one among them: those with a name that none picked has, which leave enough others
/// for the rest. So no order of picks ends with the cost half paid.
#[cold]
#[inline(never)]
pub(super) fn next<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
    left: u8,
) -> Bitboard<L::Slot> {
    let able = able.filter(|slot| {
        !s.copiable(slot).name(t).is_empty()
            && !picked.any(|other| !differ(s, t, Quality::Name, slot, other))
    });
    let rest = left.saturating_sub(1);
    able.filter(|slot| enough(s, t, beside(s, t, able, slot), rest))
}
