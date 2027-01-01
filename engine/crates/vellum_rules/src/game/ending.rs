//! Ending the game (see [CR 104](https://yawgatog.com/resources/magic-rules/#R104)) as an
//! effect says.
//!
//! Implements: CR 104.2b, CR 104.3e, CR 104.4c

use crate::continuous::layers;
use crate::fixed::Full;
use vellum_card::{PlayerRules, Players};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::LossCause;
use crate::resolution::Resolution;
use crate::sba;

/// `player` wins the game by what is resolving
/// ([CR 104.2b](https://yawgatog.com/resources/magic-rules/#R1042b)): "An effect may state
/// that a player wins the game." The game ends at once, and in a game that has ended
/// nothing more does.
pub fn win<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    player: Seat,
) -> Result<(), Full> {
    win_for(game, PlayerSet::only(player), by(resolution))
}

/// Each of `players` loses the game by what is resolving
/// ([CR 104.3e](https://yawgatog.com/resources/magic-rules/#R1043e)): "An effect may state
/// that a player loses the game." They lose at once and together.
pub fn lose<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    players: PlayerSet,
) -> Result<(), Full> {
    lose_for(game, players, by(resolution))
}

/// What is resolving, as the cause of a loss.
fn by<L: Layout>(resolution: &Resolution<'_, L>) -> LossCause<L> {
    let entry = &resolution.entry;
    LossCause::Effect {
        source: entry.object(),
        card: entry.card(),
        face: entry.face(),
        ability: entry.ability(),
    }
}

/// Each of `winners` wins the game for `cause` (CR 104.2b): each opponent of one of them
/// loses it for that cause, which leaves the winners' teams alone in the game. The first player
/// still in the game of the team that wins is the one [`crate::decision::Outcome::Win`] names.
/// Nothing in a game that has ended.
pub(crate) fn win_for<L: Layout>(
    game: &mut Game<'_, L>,
    winners: PlayerSet,
    cause: LossCause<L>,
) -> Result<(), Full> {
    if game.state.outcome().is_some() {
        return Ok(());
    }
    layers::refresh(game.state, game.table, game.sink)?;
    let s = &*game.state;
    let mut losers = PlayerSet::NOBODY;
    // A union: the order the winners are met in is nothing.
    for winner in winners.in_seat_order() {
        // See [CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012):
        // "the 'can't' effect takes precedence." A forbidden win eliminates nobody.
        if sba::losses::has_rule(s, game.table, winner, PlayerRules::CANT_WIN_GAME) {
            continue;
        }
        for loser in s.opponents_of(winner).in_seat_order() {
            losers.insert(loser);
        }
    }
    // See [CR 104.1](https://yawgatog.com/resources/magic-rules/#R1041):
    // "A game ends immediately when a player wins". An opponent who can't lose
    // can still have the game end this way.
    sba::lose_game(game.state, game.table, game.sink, losers, cause)?;
    Ok(())
}

/// Each of `losers` loses the game for `cause` (CR 104.3e), and those who lose with them. Nothing in a game that has
/// ended.
pub(crate) fn lose_for<L: Layout>(
    game: &mut Game<'_, L>,
    losers: PlayerSet,
    cause: LossCause<L>,
) -> Result<(), Full> {
    if game.state.outcome().is_none() {
        layers::refresh(game.state, game.table, game.sink)?;
        // See CR 101.2. A concession bypasses effects and goes directly to sba::end_game.
        let cant = PlayerRules::CANT_LOSE_GAME;
        let losers = losers.filter(|p| !sba::losses::has_rule(game.state, game.table, p, cant));
        let losers = sba::losses::explicit(game, losers)?;
        sba::lose_game(game.state, game.table, game.sink, losers, cause)?;
    }
    Ok(())
}

/// [`TurnEffect::WinGame`](vellum_card::TurnEffect::WinGame): "[Player] wins the game." The outcome
/// is whether the game ended.
pub(crate) fn win_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let winners = run.scene().players(players);
    let (game, resolution) = run.resolving();
    win_for(game, winners, by(resolution))?;
    Ok(ended(run))
}

/// [`TurnEffect::LoseGame`](vellum_card::TurnEffect::LoseGame): "[Player] loses the game." The
/// outcome is whether the game ended.
pub(crate) fn lose_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let losers = run.scene().players(players);
    let (game, resolution) = run.resolving();
    lose_for(game, losers, by(resolution))?;
    Ok(ended(run))
}

/// [`TurnEffect::DrawGame`](vellum_card::TurnEffect::DrawGame), "The game is a draw"
/// ([CR 104.4c](https://yawgatog.com/resources/magic-rules/#R1044c)): "An effect may state
/// that the game is a draw." Nobody wins or loses, so what says a player can't does not stop
/// it. Nothing in a game that has ended.
#[cold]
#[inline(never)]
pub(crate) fn draw_instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Outcome<L> {
    let (game, _) = run.resolving();
    if game.state.outcome().is_none() {
        sba::reveal_face_down(game.state, game.sink);
        game.state.end_game(crate::decision::Outcome::Draw);
    }
    ended(run)
}

/// The outcome of an instruction that may have ended the game.
fn ended<L: Layout>(run: &Run<'_, '_, L>) -> Outcome<L> {
    Outcome::of(Bitboard::EMPTY, u32::from(run.state().outcome().is_some()))
        .expect("0 or 1 fits in Count")
}
