//! Craft's materials that have one card type in common
//! ([`Measure::SharedCardType`](vellum_card::Measure::SharedCardType)), as "Craft with two that share a
//! card type" asks for. An object of several card types shares any of them (see [CR 205.2b]):
//! "Some objects have more than one card type (for example, an artifact creature)."
//!
//! Everything here is out of line and runs only for a cost with such a part.
//!
//! Implements: none. Counts the objects of a part the parent module declares.
//!
//! [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b

use crate::bitboard::Bitboard;
use crate::card::Types;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The objects of `able` that have a card type of `among` which at least `n` of them have. A stack
/// of tokens counts as all of them.
fn sharing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    among: Types,
    n: u8,
) -> Bitboard<L::Slot> {
    let mut found = Bitboard::EMPTY;
    for one in (0..u16::BITS).map(|k| Types(1 << k)) {
        if among.intersects(one) {
            let of_it = able.filter(|slot| s.types(t, slot).intersects(one));
            if s.each_token(of_it).count() >= u64::from(n) {
                found |= of_it;
            }
        }
    }
    found
}

/// Whether `n` objects of `able` have one card type in common (see [CR 118.3]): "A player can't pay
/// a cost without having the necessary resources to pay it fully."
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
    !sharing(s, t, able, Types(u16::MAX), n).is_empty()
}

/// The objects of `able`, which leaves out `picked`, that may be picked next with `left` still to
/// pick: those with a card type that every one of `picked` has and that enough of `able` have to
/// pick the rest. So no pick ends with the cost half paid.
#[cold]
#[inline(never)]
pub(super) fn next<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
    left: u8,
) -> Bitboard<L::Slot> {
    let common = picked
        .one_per_stack()
        .fold(Types(u16::MAX), |common, slot| {
            Types(common.0 & s.types(t, slot).0)
        });
    sharing(s, t, able, common, left)
}
