//! [`Effect::FirstWilling`]: "any player may [do this]".
//!
//! Implements: none. The turn order it offers in belongs to the interpreter module.

use vellum_card::{ChoiceEffect, Effect, Objects, Place, Players, Zone};

use super::MAY;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::interpret::scene::Outcome;
use crate::interpret::{Run, choices::yes_no, one_of};
use crate::layout::Layout;

/// The choice between instructions that `accept` offers the accepting player, and what follows
/// whichever they choose.
fn offered_either(accept: &'static Effect) -> Option<(&'static [Effect], &'static [Effect])> {
    let (first, rest) = if let Effect::Sequence([first, rest @ ..]) = accept {
        (first, rest)
    } else {
        (accept, &[][..])
    };
    let Effect::Choice(ChoiceEffect::OneOfBy {
        player: Players::ThatPlayer,
        effects,
        villainous: false,
    }) = *first
    else {
        return None;
    };
    Some((effects, rest))
}

/// [`Effect::FirstWilling`]: offers an optional action to each player of `players` in turn
/// order (starting with the active player, see [CR 101.4]). The first player who accepts is
/// bound to [`Players::ThatPlayer`] and `accept` runs once for them; if every player declines,
/// `decline` runs once.
///
/// Where `accept` begins with the accepting player's own choice between instructions ("may
/// sacrifice two lands or have this deal 5 damage"), each player is asked one question, the
/// choice with declining among its answers
/// (see [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "the player announces
/// these while applying the effect."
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
    if let Some((effects, rest)) = offered_either(accept) {
        for player in run.in_turn_order(players) {
            run.registers.that_player = Some(player);
            let chosen = one_of::choose(run, player, effects, one_of::Offer::OrNone)?;
            if let Some(chosen) = chosen {
                run.registers.outcome = before;
                run.carry_out(chosen)?;
                for effect in rest {
                    run.carry_out(effect)?;
                }
                run.registers.that_player = outer;
                return Ok(run.registers.outcome);
            }
            run.registers.that_player = outer;
        }
        run.registers.outcome = before;
        run.carry_out(decline)?;
        return Ok(run.registers.outcome);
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
