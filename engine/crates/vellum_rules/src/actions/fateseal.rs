//! Fateseal ([CR 701.29](https://yawgatog.com/resources/magic-rules/#R70129)).
//!
//! Implements: CR 701.29

use vellum_card::{Amount, Players, prompt};

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::resolution::Resolution;
use crate::zone::Place;
use crate::{zones, zones::library};

use super::scry;

/// `player` looks at the top `n` cards of `whose` library, puts any number of them on the bottom
/// of that library and the rest back on top: to fateseal N, of any player's library
/// ([CR 701.29a](https://yawgatog.com/resources/magic-rules/#R70129a)): "To 'fateseal N'
/// means to look at the top N cards of an opponent's library, then put any number of them on
/// the bottom of that library in any order and the rest on top of that library in any
/// order." Looking shows the cards to `player` alone, an exception to
/// See [CR 401.2](https://yawgatog.com/resources/magic-rules/#R4012): "Players can't look at or
/// change the order of cards in a library." Moving a card within the library is no zone change,
/// so it stays the same object. Returns the cards looked at.
///
/// One card is a yes or no, where a yes puts it on the bottom. More are dealt out in a scry's
/// prompt ([`scry::split`]). With no card there, nothing is asked. Once `player` has arranged
/// several, no other player knows which of them is where, even one who had seen a card put on
/// top of that library, so the others forget them.
pub fn fateseal<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    whose: Seat,
    n: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    let looked = library::top(game.state, whose, n);
    if looked.is_empty() {
        return Ok(looked);
    }
    zones::look_at(game, player, looked);
    let Some(top) = game.state.unstacked(looked).sole() else {
        scry::split(game, resolution, player, looked)?;
        for &slot in game.state.in_game_order(game.table, looked)?.iter() {
            for other in game.state.players().in_seat_order() {
                if other != player {
                    game.state.forget(other, slot);
                }
            }
        }
        return Ok(looked);
    };
    let top = game.state.object_ref(top);
    let fateseal = Prompt::new(Purpose::Fateseal)
        .count(1)
        .places(prompt::Place::Bottom, prompt::Place::Top);
    if choices::yes_no(game, resolution, player, fateseal, looked)? {
        library::put_into(game, player, top, Place::Bottom)?;
    }
    Ok(looked)
}

/// [`Effect::Fateseal`](vellum_card::Effect::Fateseal): "[Player] fateseals [count]", or "[player]
/// looks at the top [count] cards of [library]'s library and may put them on the bottom of that
/// library" (CR 701.29a). The library is one player's: where `library` names several, as "an
/// opponent" does in a game with several opponents, the player who fateseals chooses one of them.
/// The outcome is the cards looked at.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    library: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let mut looked = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let mut named = run.in_turn_order(library);
        let whose = match (named.next(), named.clone().next()) {
            (None, _) => continue,
            (Some(only), None) => only,
            (Some(first), Some(_)) => choices::ask_opponent(run, player, first, named)?,
        };
        let (game, resolution) = run.resolving();
        looked |= fateseal(game, resolution, player, whose, count)?;
    }
    Ok(Outcome::acted_on(run.state(), looked))
}
