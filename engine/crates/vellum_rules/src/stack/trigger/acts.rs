//! Act triggers ([`crate::card::TriggerEvent::Acts`]): a player scries, surveils or searches
//! their library. No [`crate::replacement::event::Event`] says an act, so the rule that
//! performs one raises it here, once the act is done, in a game whose cards listen for acts.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use super::match_kind;
use crate::card::Act;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::MatchedEvent;
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::Number as _;

/// Matches `player` performing `act`, a player's act with no object, against the act triggers
/// of the game. Its callers test first that a card of the game listens for acts
/// (`EventKind::Acted`), so a game without one pays that test alone.
#[cold]
#[inline(never)]
pub(crate) fn player_acted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    act: Act,
) -> Result<(), Full> {
    match_kind(
        s,
        t,
        &MatchedEvent::Acted {
            act,
            player,
            by: None,
            object: None,
            before: L::Count::ZERO,
            after: L::Count::ZERO,
        },
    )
}

/// Matches `player` spending mana on a spell so their turn total rose from `before` to
/// `after`, against the expend triggers of the game.
#[cold]
#[inline(never)]
pub(crate) fn expended<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    before: L::Count,
    after: L::Count,
) -> Result<(), Full> {
    match_kind(
        s,
        t,
        &MatchedEvent::Acted {
            act: Act::Expend,
            player,
            by: None,
            object: None,
            before,
            after,
        },
    )
}
