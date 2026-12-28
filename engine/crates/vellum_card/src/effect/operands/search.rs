//! The expressions of a library search.

use super::Operands;
use crate::effect::{Amount, Found, Players};
use crate::filter::Filter;

/// The expressions of [`crate::Effect::Search`]: its own, and those that say where a found card
/// goes.
pub(super) const fn search<'a>(
    player: &'a Players,
    filter: &'a Filter,
    count: &'a Amount,
    found: &'a Found,
) -> Operands<'a> {
    Operands {
        condition: found.condition(),
        size: found.counters(),
        also: found.placed_filter(),
        others: found.attached_to(),
        ..Operands::of_players(player)
            .amount(count)
            .filter(Some(filter))
    }
}
