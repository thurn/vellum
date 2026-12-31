//! An action offered to several players in turn, of whom the first who agrees takes it
//! ([`Effect::FirstWilling`]).
//!
//! Implements: none. The resolution choice rule belongs to the choices module.

use vellum_card::{ChoiceEffect, Effect, Objects, Place, Players, Zone};

use super::MAY;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::interpret::scene::Outcome;
use crate::interpret::{Run, choices::yes_no, one_of};
use crate::layout::Layout;

/// [`Effect::FirstWilling`]: offers an optional action to each player of `players` in turn
/// order (starting with the active player, see [CR 101.4]). The first player who accepts is
/// bound to [`Players::ThatPlayer`] and `accept` runs once for them; if every player declines,
/// `decline` runs once.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
#[cold]
#[inline(never)]
pub(in crate::interpret) fn first_willing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    accept: &'static Effect,
    decline: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let before = run.registers.outcome;
    let outer = run.registers.that_player;
    let steps = if let Effect::Sequence(steps) = accept {
        steps
    } else {
        std::slice::from_ref(accept)
    };
    if let [
        first @ Effect::Choice(ChoiceEffect::OneOfBy {
            player: Players::ThatPlayer,
            effects,
            villainous: false,
        }),
        rest @ ..,
    ] = steps
    {
        crate::coverage::hit(first);
        return first_choosing(run, players, effects, rest, decline);
    }
    // A move is asked about with the objects it moves, and not at all with none to move.
    let moved = if let Effect::PutIntoGraveyard(objects)
    | Effect::Sequence(&[Effect::PutIntoGraveyard(objects), ..]) = *accept
    {
        Some((objects, Zone::Graveyard, Place::Graveyard))
    } else if let Effect::Sequence(&[Effect::Exile(objects @ Objects::Those), ..]) = *accept {
        Some((objects, Zone::Exile, Place::Exile))
    } else {
        None
    };
    let (mut prompt, mut about) = (MAY, Bitboard::EMPTY);
    if let Some((objects, zone, place)) = moved {
        about = run.elsewhere_than(objects, zone);
        if about.is_empty() {
            run.registers.outcome = before;
            run.carry_out(decline)?;
            return Ok(run.registers.outcome);
        }
        prompt = Prompt::new(Purpose::Move).places(place, Place::None);
    }
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let agreed = yes_no(game, resolution, player, prompt, about)?;
        if agreed {
            run.took_optional_action()?;
            run.registers.that_player = Some(player);
            run.registers.outcome = before;
            run.carry_out(accept)?;
            run.registers.that_player = outer;
            return Ok(run.registers.outcome);
        }
    }
    run.registers.outcome = before;
    run.carry_out(decline)?;
    Ok(run.registers.outcome)
}

/// [`first_willing`] for "any player may [do this] or [do that]": one question offers each player
/// both actions and declining (see [CR 608.2d]): "the player announces these while applying the
/// effect." `rest` runs after the action that the first player to choose one takes.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn first_choosing<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    effects: &'static [Effect],
    rest: &'static [Effect],
    decline: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let before = run.registers.outcome;
    let outer = run.registers.that_player;
    for player in run.in_turn_order(players) {
        run.registers.that_player = Some(player);
        let offer = one_of::Offer::OrNone;
        let chosen = one_of::choose(run, player, effects, offer)?;
        if let Some(effect) = chosen {
            run.registers.outcome = before;
            run.carry_out(effect)?;
            let outcome = run.registers.outcome;
            let outcome = run.carry_out_sequence_after(outcome, rest)?;
            run.registers.that_player = outer;
            return Ok(outcome);
        }
    }
    run.registers.that_player = outer;
    run.registers.outcome = before;
    run.carry_out(decline)?;
    Ok(run.registers.outcome)
}
