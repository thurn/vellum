//! "To a random opponent" ([`vellum_card::Recipients::RandomOpponent`]).
//!
//! Implements: none. The parent module deals the damage.

use crate::PlayerSet;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::Layout;

/// One opponent of the player whose spell or ability resolves, each as likely, or nobody if they
/// have none. With one opponent nothing is left to chance.
#[cold]
#[inline(never)]
pub(super) fn pick<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<PlayerSet, Full> {
    let you = run.you();
    let opponents = run.state().opponents_of(you);
    let count = opponents.count();
    if count <= 1 {
        return Ok(opponents);
    }
    let game = run.game();
    let picked = crate::chance::random_number(game.state, game.sink, you, 1, count)?;
    let place = usize::try_from(picked - 1).map_err(|_| Full::here())?;
    let mut in_order = run.state().players_in_turn_order(opponents);
    Ok(in_order
        .nth(place)
        .map_or(PlayerSet::NOBODY, PlayerSet::only))
}
