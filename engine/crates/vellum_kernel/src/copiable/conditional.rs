//! Copy exceptions that apply only if the copy isn't what they say it becomes
//! ([`CopyChange::IfNotCreature`]).
//!
//! Implements: none. Part of the exceptions of a copy effect, as its parent module's are.

use vellum_card::{CopyChange, ExceptIx, Types, Words};

use super::Copiable;
use super::additions::Addition;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::table::GameTable;

/// The exception that `addition` names for a copy that isn't a creature, if it names one.
#[inline]
pub(super) fn unless_creature<L: Layout>(
    addition: Addition<L::Card>,
    t: &GameTable,
) -> Option<ExceptIx> {
    (addition.changes(t).iter()).find_map(|change| {
        if let CopyChange::IfNotCreature(then) = *change {
            Some(then)
        } else {
            None
        }
    })
}

/// `values` with the exception at `then` of the face that lists `addition`, where they aren't a
/// creature card's: "If the token isn't a creature, it becomes a 2/2 Robot Villain creature in
/// addition to its other types." A copy of the copy takes both exceptions, so it has the same
/// values.
#[cold]
#[inline(never)]
pub(super) fn apply<L: Layout>(
    values: Copiable<L>,
    addition: Addition<L::Card>,
    then: ExceptIx,
    t: &GameTable,
    words: &Words,
) -> Result<Copiable<L>, Full> {
    if values.types(t).intersects(Types::CREATURE) {
        return Ok(values);
    }
    let then = Addition::listed(t, addition.card(), addition.face(), then);
    values.with_addition_read(then, t, words)
}
