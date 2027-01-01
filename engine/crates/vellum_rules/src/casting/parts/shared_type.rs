//! A part of a cost paid with two creatures that have a creature type in common
//! ([`Measure::SharedCreatureType`](vellum_card::Measure::SharedCreatureType)), as "Tap two untapped
//! creatures you control that share a creature type" is. One with changeling pairs with any that
//! has a creature type, and one that has none pairs with nothing. Two tokens of one stack pair with
//! each other if they have a type.
//!
//! Everything here is out of line and runs only for a cost with such a part.
//!
//! Implements: none. Counts the objects of a part the parent module declares.

use vellum_kernel::filter::creature_types;

use super::tap_beside_mana;
use crate::bitboard::Bitboard;
use crate::casting::targets::together::one_in_all;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether the objects in `a` and `b` have a creature type in common.
#[cold]
#[inline(never)]
pub fn share_creature_type<L: Layout>(s: &State<L>, t: &GameTable, a: L::Slot, b: L::Slot) -> bool {
    one_in_all(t, &[creature_types(s, t, a), creature_types(s, t, b)])
}

/// The objects of `able` that share a creature type with the one in `slot`, that slot among them
/// only for another token of its stack.
pub(super) fn mates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    able.filter(|other| {
        (other != slot || s.multiplicity(slot) > 1) && share_creature_type(s, t, slot, other)
    })
}

/// Whether two of `able` that share a creature type can be left out of the mana payment so that
/// `pays` still covers it, asked with the permanents that may not tap for mana: `exclude` and the
/// two ([`tap_beside_mana`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn beside_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    exclude: Bitboard<L::Slot>,
    pays: &impl Fn(&State<L>, Bitboard<L::Slot>) -> bool,
) -> Result<bool, Full> {
    let full = std::cell::Cell::new(None);
    let found = able.any(|slot| {
        let mut kept = exclude;
        if s.multiplicity(slot) == 1 {
            kept.insert(slot);
        }
        let mates = mates(s, t, able, slot);
        !mates.is_empty()
            && tap_beside_mana(s, mates, 1, kept, pays).unwrap_or_else(|error| {
                full.set(Some(error));
                false
            })
    });
    full.get().map_or(Ok(found), Err)
}

/// Whether two objects of `able` share a creature type (see [CR 118.3]): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn payable<L: Layout>(s: &State<L>, t: &GameTable, able: Bitboard<L::Slot>) -> bool {
    able.any(|slot| !mates(s, t, able, slot).is_empty())
}

/// The objects of `able`, which leaves out `picked`, that may be picked next: first one that has
/// another to go with it, then one that shares a creature type with that. So no first pick ends
/// with the cost half paid.
#[cold]
#[inline(never)]
pub(super) fn next<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    able: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if picked.is_empty() {
        return able.filter(|slot| !mates(s, t, able, slot).is_empty());
    }
    able.filter(|slot| !picked.any(|other| !share_creature_type(s, t, slot, other)))
}
