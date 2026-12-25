//! The return of the objects exiled until a permanent leaves the battlefield, as it leaves.
//!
//! Implements: none. The second effect of a pair that `objects::one_shot` starts (see CR 610.3).

use super::{Entry, Reason, Sink, move_batch};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{ObjectMarks, State, Zone};
use crate::table::GameTable;

/// Returns `returning`, the objects exiled until a permanent that just left the battlefield left
/// it, each to the zone it was exiled from (see [CR 610.3]): "This second one-shot effect returns
/// the object to its previous zone." That is the battlefield, or its owner's hand for a card with
/// [`ObjectMarks::RETURNS_TO_HAND`]. See [CR 610.3c]: "An object returned to the battlefield this
/// way returns under its owner's control unless otherwise specified."
///
/// [CR 610.3]: https://yawgatog.com/resources/magic-rules/#R6103
/// [CR 610.3c]: https://yawgatog.com/resources/magic-rules/#R6103c
#[cold]
#[inline(never)]
pub(super) fn return_exiled<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    returning: Bitboard<L::Slot>,
) -> Result<(), Full> {
    // Read before the first of them moves, which ends its marks.
    let to_hand = returning & s.marked(ObjectMarks::RETURNS_TO_HAND);
    for (objects, zone) in [
        (returning & !to_hand, Zone::Battlefield),
        (to_hand, Zone::Hand),
    ] {
        if objects.is_empty() {
            continue;
        }
        sink.together_with_last();
        let entry = Entry::default();
        let result = move_batch(s, t, sink, objects, zone, Reason::Return, entry);
        sink.apart();
        result?;
    }
    Ok(())
}
