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

/// The permanents whose [`RuleKind::ControlSearchAndExileFound`] applies while `searcher`
/// searches `owner`'s library (only when `searcher == owner`, their own library), paired with
/// each permanent's controller and ordered by ascending timestamp so the last entry is the most
/// recently created controlling effect (see [CR 724.1a]). One bit test when no card in the game
/// says so.
///
/// [CR 724.1a]: https://yawgatog.com/resources/magic-rules/#R7241a
#[inline]
pub(crate) fn search_controllers<L: Layout>(
    game: &mut Game<'_, L>,
    searcher: Seat,
    owner: Seat,
) -> Result<Vec<(L::Slot, Seat)>, Full> {
    if searcher != owner
        || game
            .table
            .rules_of(RuleKind::ControlSearchAndExileFound)
            .is_empty()
    {
        return Ok(Vec::new());
    }
    active_search_controllers(game, searcher)
}

#[cold]
#[inline(never)]
fn active_search_controllers<L: Layout>(
    game: &mut Game<'_, L>,
    searcher: Seat,
) -> Result<Vec<(L::Slot, Seat)>, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (&*game.state, game.table);
    let mut found: Vec<(L::Slot, Seat, u16)> = makers(s, t, RuleKind::ControlSearchAndExileFound)
        .filter(|&(maker, id, controller)| {
            filter::is_for(&t.rule(id).players, searcher, controller)
                && !ignoring::ignores(s, t, maker, searcher)
        })
        .map(|(maker, _, controller)| (maker, controller, s.object(maker).timestamp()))
        .collect();
    found.sort_by_key(|&(_, _, ts)| ts);
    Ok(found
        .into_iter()
        .map(|(maker, controller, _)| (maker, controller))
        .collect())
}
