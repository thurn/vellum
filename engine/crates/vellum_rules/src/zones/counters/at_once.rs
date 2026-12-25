//! Counters that several sources of damage put at one time, or that one instruction puts on a
//! player in several kinds: in a game with an ability that listens for counters put, the "one or
//! more counters" abilities see all of them once they are done, and trigger once for each
//! permanent and each player (see CR 603.2c).
//!
//! Implements: none. Puts counters as its parent module does (CR 122.6).

use vellum_kernel::reference::Permanent;

use super::together::{put_apart, refresh};
use super::{Putter, listened, note_put};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::{CounterAction, MatchedEvent, Sink};
use crate::stack::trigger;
use crate::state::CounterKind;
use crate::table::GameTable;

/// Keeps the counters put from now until [`finish`] as put at one time, as those of a combat
/// damage step are (see [CR 510.2]): "Second, all combat damage that's been assigned is dealt
/// simultaneously." So a player dealt combat damage by two creatures with toxic gets the poison
/// counters of both as one event. One test in a game with no ability that listens for counters
/// put.
///
/// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
#[inline]
pub(crate) fn begin<L: Layout>(t: &GameTable, sink: &mut Sink<L>) {
    if listened(t) {
        sink.counters_put = Some(Box::default());
    }
}

/// Matches the "one or more counters" abilities against the counters put since [`begin`], once
/// for each permanent and each player they were put on, and returns `done`, what was done since
/// then. If that stopped, its counters are taken back with it, so those kept are forgotten.
#[inline]
pub(crate) fn finish<L: Layout, T, E: From<Full>>(
    game: &mut Game<'_, L>,
    done: Result<T, E>,
) -> Result<T, E> {
    if game.sink.counters_put.is_some() {
        if done.is_ok() {
            match_kept(game)?;
        } else {
            game.sink.counters_put = None;
        }
    }
    done
}

#[cold]
#[inline(never)]
fn match_kept<L: Layout>(game: &mut Game<'_, L>) -> Result<(), Full> {
    let Some(put) = game.sink.counters_put.take() else {
        return Ok(());
    };
    refresh(game)?;
    trigger::match_batched_counters(game.state, game.table, &put.on_permanents)?;
    for &(object, kind, count, _) in put.on_permanents.iter().flatten() {
        note_put(game.state, game.table, object, kind, count)?;
    }
    for &(player, by, count) in &put.on_players {
        let e = MatchedEvent::CountersPutOnPlayer { player, count, by };
        trigger::match_built(game.state, game.table, &e)?;
    }
    Ok(())
}

/// Matches `count` counters that `by` just put on `player` against the abilities that listen for
/// counters put on a permanent or player, or keeps them for [`finish`], added to the others `by`
/// put on that player at the same time.
#[cold]
#[inline(never)]
pub(super) fn on_player<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    by: Seat,
    count: L::Count,
) -> Result<(), Full> {
    if let Some(put) = &mut game.sink.counters_put {
        let mut kept = put.on_players.iter_mut();
        if let Some((.., all)) = kept.find(|(on, from, _)| (*on, *from) == (player, by)) {
            *all = all.checked_add(count).ok_or(Full::here())?;
        } else {
            put.on_players.push((player, by, count));
        }
        return Ok(());
    }
    refresh(game)?;
    let e = MatchedEvent::CountersPutOnPlayer { player, count, by };
    trigger::match_built(game.state, game.table, &e)
}

/// Puts `count` counters of `kind` on `permanent` as [`super::add`] does, but between [`begin`]
/// and [`finish`] keeps the placement for the "one or more" abilities.
pub(crate) fn on_permanent<L: Layout>(
    game: &mut Game<'_, L>,
    permanent: Permanent<L>,
    kind: CounterKind,
    count: L::Count,
    by: Putter,
) -> Result<(), Full> {
    if game.sink.counters_put.is_none() {
        return super::add(game, permanent, kind, count, by);
    }
    let placed = put_apart(game, permanent, kind, count, by, CounterAction::Plain)?;
    if let Some(put) = &mut game.sink.counters_put
        && placed.is_some()
    {
        put.on_permanents.push(placed);
    }
    Ok(())
}
