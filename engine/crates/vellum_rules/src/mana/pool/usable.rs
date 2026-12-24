//! Which restricted sources a payment may count.
//!
//! Implements: none. The pool module declares the rules of payability.

use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::mana::remembered::{Paying, Restricted};
use crate::state::State;
use crate::table::GameTable;

/// The entries of `restricted` whose mana `paying` accepts, of sources not in `exclude`: one
/// for each source, which taps once, for one of its abilities.
pub(super) fn usable<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    restricted: &'a [Restricted<L>],
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> impl Iterator<Item = &'a Restricted<L>> {
    let accepted = move |r: &Restricted<L>| {
        !exclude.contains(r.slot) && paying.accepts(s, t, r.restriction, r.chosen_type)
    };
    (restricted.iter().enumerate()).filter_map(move |(i, r)| {
        let first = !restricted[..i]
            .iter()
            .any(|other| other.slot == r.slot && accepted(other));
        (accepted(r) && first).then_some(r)
    })
}
