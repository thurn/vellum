//! A part of a cost paid with several cards that have one color in common
//! ([`Measure::SharedColor`](vellum_card::Measure::SharedColor)), as "Reveal two cards from your
//! hand that share a color" is. A colorless card shares no color with any (see [CR 105.2c]): "A
//! colorless object has no color." A card's own colors are compared, not its color identity.
//!
//! Everything here is out of line and runs only for a cost with such a part.
//!
//! Implements: none. Counts the objects of a part the parent module declares.
//!
//! [CR 105.2c]: https://yawgatog.com/resources/magic-rules/#R1052c

use crate::bitboard::Bitboard;
use crate::card::Colors;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The objects of `able` that have a color of `among` which at least `n` of them have.
fn sharing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    among: Colors,
    n: u8,
) -> Bitboard<L::Slot> {
    let mut found = Bitboard::EMPTY;
    for color in (0..5).map(|k| Colors(1 << k)) {
        if among.intersects(color) {
            let of_it = able.filter(|slot| s.colors(t, slot).intersects(color));
            if s.each_token(of_it).count() >= u64::from(n) {
                found |= of_it;
            }
        }
    }
    found
}

/// Whether `n` objects of `able` have one color in common (see [CR 118.3]): "A player can't pay a
/// cost without having the necessary resources to pay it fully."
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
    !sharing(s, t, able, Colors::ALL, n).is_empty()
}

/// The objects of `able`, which leaves out `picked`, that may be picked next with `left` still to
/// pick: those with a color that every one of `picked` has and that enough of `able` have to pick
/// the rest. So no pick ends with the cost half paid.
#[cold]
#[inline(never)]
pub(super) fn next<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
    left: u8,
) -> Bitboard<L::Slot> {
    let common = picked.one_per_stack().fold(Colors::ALL, |common, slot| {
        Colors(common.0 & s.colors(t, slot).0)
    });
    sharing(s, t, able, common, left)
}
