//! Whether a permanent's controller controls few enough permanents of some kind
//! ([`Filter::ControllerHasAtMost`]).
//!
//! Implements: none. Counts permanents for a filter of the card vocabulary.

use vellum_card::{Filter, Words};

use super::Evaluate as _;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// Whether the permanent in `slot` is controlled by a player who controls at most `most` permanents
/// that `counted` accepts, read for `you` through `words` with the value `x` of X. A slot that
/// stands for several identical tokens counts each of them. An object off the battlefield has no
/// such controller. Out of line: only a game with a card that asks comes here.
#[cold]
#[inline(never)]
pub(super) fn controller_has_at_most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (most, counted): (u8, &Filter),
    (you, words, x): (Seat, &Words, u64),
) -> bool {
    if !s.object(slot).on_battlefield() {
        return false;
    }
    let controller = s.controller(slot);
    let count = (s.battlefield().iter())
        .filter(|&&other| {
            s.controller(other) == controller && counted.matches_wide(s, t, other, you, words, x)
        })
        .fold(0_u64, |sum, &other| {
            sum.saturating_add(s.multiplicity(other))
        });
    count <= u64::from(most)
}
