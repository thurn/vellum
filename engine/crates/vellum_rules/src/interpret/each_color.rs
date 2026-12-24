//! [`vellum_card::Effect::ForEachColor`]: "For each color, put a +1/+1 counter on a Dragon you
//! control of that color." The five choices are made first, and then the counters are put
//! together.
//!
//! Implements: none. The choice module asks each question, and the counters module puts the
//! counters.

use vellum_card::{Colors, Effect, Objects};
use vellum_kernel::chosen::ChosenValue;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choose};
use crate::layout::Layout;
use crate::zones::counters;

/// Carries out the choice of `body` once for each color in the rules' order, each asked of the
/// player with what was picked for the colors before (see [CR 608.2d]): "the player announces
/// these while applying the effect." A color with no candidate chooses nothing (see CR 609.3).
/// Then the counters go on every pick at the same time, as many on each as it was picked for.
/// The outcome is the permanents that got a counter, and how many counters were put.
///
/// Out of line: only a game with a card that says "for each color" comes here.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    body: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let &Effect::Sequence(
        &[
            Effect::Choose {
                player,
                among,
                prompt,
                optional,
                hidden,
            },
            Effect::AddCounters {
                objects: Objects::Those,
                kind,
                count,
            },
        ],
    ) = body
    else {
        unreachable!("the definition check refuses another body (`Malformed::ForEachColor`)");
    };
    let outer = run.chosen_value();
    let mut picks: [Option<L::Slot>; 5] = [None; 5];
    let mut picked = Bitboard::EMPTY;
    for ((pick, color), place) in picks.iter_mut().zip(Colors::EACH).zip(0..) {
        run.remember_chosen(ChosenValue::Color(color));
        let prompt = prompt.count(place);
        let how = (optional, hidden);
        let chosen = choose::about_instruction(run, player, among, prompt, how, picked)?;
        *pick = chosen.objects.min(|slot| slot);
        picked |= chosen.objects;
    }
    run.restore_chosen(outer);
    Ok(counters::add_picked(run, &picks, kind, count)?)
}
