//! Who creates the tokens an effect would have a player create, where an effect has another player
//! create them instead ([`Rewrite::CreateUnder`]).
//!
//! Implements: none. Applies the replacement rules of the modules above to one kind of effect.

use vellum_card::{Players, Replaced, Replacement, Rewrite};

use super::super::lasting::replacement_of;
use super::{Applied, MOST, Origin, OriginIn};
use crate::card::{Prompt, Purpose};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};

/// The player who creates the tokens that an effect would have `player` create. It is asked
/// before every other replacement of token creation, and before what the tokens attack is chosen,
/// since all of those are read for the player it gives (see [CR 616.1b]): "If any of the
/// replacement and/or prevention effects would modify under whose control an object would enter the
/// battlefield, one of them must be chosen." One AND while no effect of a resolved spell or
/// ability replaces anything.
///
/// [CR 616.1b]: https://yawgatog.com/resources/magic-rules/#R6161b
#[inline]
pub(crate) fn creator<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<Seat, Full> {
    if !game.state().has_lasting_replacements() {
        return Ok(player);
    }
    redirected(game, player)
}

/// [`creator`] while such an effect may be in force. Whoever would create the tokens now chooses
/// which effect applies next, and each applies once (see [CR 614.5]): "A replacement effect doesn't
/// invoke itself repeatedly; it gets only one opportunity to affect an event or any modified events
/// that may replace that event." So with one effect of each of two opponents, the tokens an effect
/// would have one of them create go to the other and back. Effects of one player do the same, so
/// the choice is of a player, and nothing is asked with one to choose.
///
/// A player who has left the game creates no token (see CR 800.4b), and their effects have no
/// "you" to give one to.
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
#[cold]
#[inline(never)]
fn redirected<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<Seat, Full> {
    let playing = game.state().players();
    if !playing.contains(player) {
        return Ok(player);
    }
    let mut creator = player;
    let mut applied = Applied::<L>::default();
    loop {
        // The first effect of each player who may take the tokens.
        let mut found = <L::Queue<Option<(Seat, OriginIn<L>)>, MOST>>::default();
        for at in game.state().lasting_replacements() {
            let Some(&Replacement {
                replaces: Replaced::Tokens { players, .. },
                rewrite: Rewrite::CreateUnder(Players::You),
            }) = replacement_of(game.table(), &at)
            else {
                continue;
            };
            let from = Origin::Lasting(at.timestamp, at.source);
            if playing.contains(at.player)
                && crate::filter::is_for(&players, creator, at.player)
                && !applied.as_slice().contains(&Some(from))
                && !(found.as_slice().iter().flatten()).any(|&(taker, _)| taker == at.player)
            {
                found.push(Some((at.player, from)))?;
            }
        }
        let taker = match found.as_slice() {
            [] => return Ok(creator),
            [only] => *only,
            several => {
                let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
                for &(taker, _) in several.iter().flatten() {
                    options.push(Opt::Player(taker))?;
                }
                let prompt = Prompt::new(Purpose::ChoosePlayer);
                let d = Decision::options(creator, DecisionKind::ChooseObject, options, prompt);
                let answer = super::super::answer(game.state, game.sink, &d)?;
                let chosen = d.candidates.option(answer);
                (several.iter().copied())
                    .find(|taker| taker.is_some_and(|(to, _)| chosen == Some(Opt::Player(to))))
                    .flatten()
            }
        };
        let Some((taker, from)) = taker else {
            return Ok(creator);
        };
        applied.push(Some(from))?;
        creator = taker;
    }
}
