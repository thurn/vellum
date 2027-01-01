//! Choosing the members of a set that pass a [`Filter`]: [`super::Evaluate::select_x`].
//!
//! Implements: none. Each test is the one [`super::Evaluate::matches_wide`] makes.

use vellum_card::Words;

use super::common::{controlled_by, derived_of, needs_layers, types_of};
use super::{Evaluate as _, Filter};
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The members of `within` that pass `filter`. A filter made of others narrows the set by one of
/// them at a time, so each is read once for the set and not again for every object, and an object
/// meets the same tests, in the same order, as it would alone. A search of a library and the count
/// of a "for each" read many objects, most of which their first test turns away.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "any filter with no faster way is asked of each object"
)]
#[inline(never)]
pub(super) fn select<L: Layout>(
    filter: &Filter,
    s: &State<L>,
    t: &GameTable,
    within: Bitboard<L::Slot>,
    you: Seat,
    words: &Words,
    x: u32,
) -> Bitboard<L::Slot> {
    if within.is_empty() {
        return within;
    }
    match *filter {
        Filter::Any => within,
        Filter::All(filters) => filters
            .iter()
            .fold(within, |left, f| select(f, s, t, left, you, words, x)),
        Filter::AnyOf(filters) => filters.iter().fold(Bitboard::EMPTY, |found, f| {
            found | select(f, s, t, within & !found, you, words, x)
        }),
        Filter::Not(f) => within & !select(f, s, t, within, you, words, x),
        Filter::Types(types) => within.filter(|slot| types_of(s, t, slot).intersects(types)),
        Filter::Whose(players) => within.filter(|slot| controlled_by(s, slot, players, you, x)),
        Filter::SubtypeWord(word) if !needs_layers(s, t) => {
            let subtype = word.read(words);
            within.filter(|slot| match derived_of(s, slot) {
                Some(d) => d.subtypes.contains(t.subtypes(), subtype),
                // Each candidate's type line is read through its own words.
                None => (s.definition(slot).face(t).subtypes).names(subtype, &s.words_of(slot)),
            })
        }
        _ => within.filter(|slot| filter.matches_x(s, t, slot, you, words, x)),
    }
}
