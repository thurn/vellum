//! Whether a player may search a library.
//!
//! Implements: none. The search module implements searching (see CR 701.23).

use super::{Layout, RuleKind, Seat, cant_search_own_library, makers};
use crate::continuous::layers;
use crate::filter;
use crate::fixed::Full;
use crate::game::{Game, ignoring};

/// Whether something stops `searcher` from searching `owner`'s library as a spell or ability that
/// `controller` controls tells them to (see [CR 101.2]): "When a rule or effect allows or directs
/// something to happen, and another effect states that it can't happen, the "can't" effect takes
/// precedence." Such a search is skipped: it finds nothing, shows no card and triggers nothing.
///
/// It is an effect that keeps players' spells and abilities from having them search their own
/// library ([`cant_search_own_library`]), a resolved effect that says players can't search libraries
/// ([`vellum_card::Governed::SearchLibraries`]), or a permanent that says so and whose effect the
/// searcher doesn't ignore ([`ignoring`]). Two tests while no card of the game says either.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_search<L: Layout>(
    game: &mut Game<'_, L>,
    searcher: Seat,
    owner: Seat,
    controller: Seat,
) -> Result<bool, Full> {
    if searcher == owner
        && searcher == controller
        && cant_search_own_library(game.state, game.table, searcher)
    {
        return Ok(true);
    }
    let of_kind = game.table.rules_of(RuleKind::CantSearchLibraries);
    if of_kind.is_empty() {
        return Ok(false);
    }
    // "Players can't search libraries this turn.": no permanent says it, so nobody ignores it.
    if !(game.state.started_rules_for(searcher).common(of_kind)).is_empty() {
        return Ok(true);
    }
    banned(game, searcher)
}

/// Whether a permanent says that `searcher` can't search libraries, and they don't ignore it.
#[cold]
#[inline(never)]
fn banned<L: Layout>(game: &mut Game<'_, L>, searcher: Seat) -> Result<bool, Full> {
    // An instruction before the search may have changed what the layers read, as one that exiles a
    // creature and then lets its controller search does.
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (&*game.state, game.table);
    Ok(
        makers(s, t, RuleKind::CantSearchLibraries).any(|(maker, id, controller)| {
            filter::is_for(&t.rule(id).players, searcher, controller)
                && !ignoring::ignores(s, t, maker, searcher)
        }),
    )
}
