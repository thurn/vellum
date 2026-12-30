//! "Each opponent chooses money, friends, or secrets", "for each player, choose friend or foe" and
//! "each opponent may investigate. Each opponent who doesn't loses 1 life"
//! ([`vellum_card::ChoiceEffect::CollectOptions`]).
//!
//! Implements: none. Other modules own turn order (see CR 101.4) and the questions.

use vellum_card::{ChoiceEffect, Effect, Players, Prompt, Purpose};
use vellum_kernel::event::Event;

use crate::PlayerSet;
use crate::card::Stop;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices, may};
use crate::layout::Layout;

/// Records one answer for each of `players` in turn order, before anything is done with any of them
/// (see [CR 101.4]): "First, the active player ... makes any choices required, then the next player
/// in turn order ... makes any choices required ... Then the actions happen simultaneously." Each
/// answers for themselves where `chooser` names the same players, and otherwise that one player
/// answers for all. Then each of `effects` is carried out for the players with its answer, in the
/// order written, and one whose answer nobody has is passed over.
///
/// Every answer may be given, even one that has its player do something impossible, because it is the
/// player who is chosen for it, not the action. The answers are kept for the rest of the
/// resolution. The outcome is what all of the effects did.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    (players, chooser): (Players, Players),
    options: &'static [&'static str],
    effects: &'static [Effect],
) -> Result<Outcome<L>, Stop> {
    let for_all = if chooser == players {
        None
    } else if let Some(chooser) = run.chooser(chooser) {
        Some(chooser)
    } else {
        return Ok(Outcome::NOTHING);
    };
    let mut collected = [PlayerSet::NOBODY; ChoiceEffect::MOST_COLLECTED];
    let asked: Vec<Seat> = run.in_turn_order(players).collect();
    for player in asked {
        collected[answer(run, player, for_all, options)?].insert(player);
    }
    run.registers.collected = collected;
    let before = run.registers.outcome;
    let mut together = Outcome::NOTHING;
    for (effect, respondents) in effects.iter().zip(collected) {
        if respondents.is_empty() {
            continue;
        }
        run.registers.outcome = before;
        run.carry_out(effect)?;
        together = together.with(run.registers.outcome)?;
    }
    Ok(together)
}

/// The place of the answer that `player` gives, or that the player `for_all` gives for them. A sole
/// option is a yes or no, and its answers are the option and declining it.
fn answer<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    for_all: Option<Seat>,
    options: &'static [&'static str],
) -> Result<usize, Stop> {
    if options.len() == 1 {
        let agreed = may::agrees(run, for_all.unwrap_or(player))?;
        return Ok(usize::from(!agreed));
    }
    let mut prompt = Prompt::new(Purpose::OneOf);
    if for_all.is_some() {
        // The count says whom the answer is for: one more than their seat.
        prompt = prompt.count(u16::from(player.get()) + 1);
    }
    let places = (0_u8..).take(options.len());
    let (game, resolution) = run.resolving();
    let asked = for_all.unwrap_or(player);
    let place = usize::from(choices::number_among(
        game, resolution, asked, places, prompt,
    )?);
    // Every player learns an answer, and whom it is about, before the next is given. As with a vote
    // that another player chooses, it is told of the player it is for, not of the one who chose it.
    run.game().sink.note(Event::Voted {
        player,
        option: options[place],
    });
    Ok(place)
}
