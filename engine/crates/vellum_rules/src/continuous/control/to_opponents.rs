//! "For each of those permanents, choose a different opponent. Each opponent gains control of the
//! permanent for which they were chosen."
//!
//! Implements: none. The parent module gives the control.

use vellum_card::{Objects, Players, Prompt, Purpose};
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::{control_changes, give_control, layers, rule_change};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{DecisionKind, Opt};
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::state::Duration;
use crate::zones::tokens::stack::split_permanent;

/// [`ChoiceEffect::DistributeControlToOpponents`](vellum_card::ChoiceEffect::DistributeControlToOpponents):
/// the controller of what is resolving chooses, for each of the permanents in game order, an
/// opponent not chosen yet (see CR 608.2d). Each token of a stack is a permanent of its own. Once
/// every opponent is chosen, the permanents left have nobody to go to and stay (see CR 609.3).
/// Then all of them change hands together, for the rest of the game (see CR 611.2a). The outcome
/// is every permanent an opponent was chosen for.
#[cold]
#[inline(never)]
pub(crate) fn to_opponents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let slots = run.permanents(objects).slots();
    let you = run.you();
    let mut open: Vec<Seat> = run.in_turn_order(Players::EachOpponent).collect();
    let mut chosen: Vec<(L::Slot, Seat)> = Vec::with_capacity(open.len());
    let game = run.game();
    let order = game.state.in_game_order(game.table, slots)?;
    for &slot in order.iter() {
        for _ in 0..run.state().multiplicity(slot) {
            if open.is_empty() {
                break;
            }
            let options = open.iter().map(|&opponent| Opt::Player(opponent));
            let (game, resolution) = run.resolving();
            let answer = choices::option(
                game,
                resolution,
                you,
                DecisionKind::ChooseObject,
                options,
                Prompt::new(Purpose::ChoosePlayer),
                Bitboard::single(slot),
            )?;
            let Opt::Player(opponent) = answer else {
                unreachable!("an answer among the players offered")
            };
            open.retain(|&other| other != opponent);
            chosen.push((slot, opponent));
        }
    }
    let mut given = Bitboard::EMPTY;
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    chosen.retain(|&(slot, opponent)| {
        !rule_change::cant_gain_control(game.state, game.table, slot, opponent)
    });
    for (slot, opponent) in chosen {
        let (game, resolution) = run.resolving();
        let Some(mut permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        if L::Multiplicity::SUPPORTED && game.state.multiplicity(slot) > 1 {
            permanent = split_permanent(game.state, game.sink, permanent)?;
        }
        given.insert(permanent.slot());
        let lasting = (Duration::Indefinite, None);
        give_control(game, resolution, permanent, opponent, lasting)?;
    }
    control_changes::changed(run.game())?;
    Ok(Outcome::acted_on(run.state(), given))
}
