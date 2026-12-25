//! Rolling a die (see [CR 706](https://yawgatog.com/resources/magic-rules/#R706)).
//!
//! Implements: CR 706.1, CR 706.2, CR 706.3, CR 706.6

use vellum_card::{Effect, Roll};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::chance;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::amounts::extra_dice_ignore_lowest;
use crate::replacement::event::Event;

/// Rolls `1 + extra` identical `sides`-sided dice for `player` and ignores the `extra` lowest
/// rolls ([CR 706.6]), returning the kept natural result ([CR 706.2]). Because all dice have the
/// same faces, ignoring the `extra` lowest always leaves the single highest roll, and tied
/// lowest rolls produce the same kept value.
///
/// Each die has "N equally likely outcomes, numbered from 1 to N" ([CR 706.1a]). One draw from the
/// game's randomness decides it (architecture §14), or while a save replays, its record
/// ([`chance`]).
///
/// [CR 706.1a]: https://yawgatog.com/resources/magic-rules/#R7061a
/// [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
/// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
fn roll_natural<L: Layout>(game: &mut Game<'_, L>, player: Seat, sides: u8) -> Result<u8, Full> {
    let ignored = extra_dice_ignore_lowest(game, player)?;
    chance::roll(game.state, game.sink, player, sides, ignored)
}

/// [`Effect::RollDie`]: "Roll a d[sides]." and its results table, all one ability
/// ([CR 706.3b]): "An instruction to roll one or more dice, ... any additional instructions
/// based on the result of the roll, and the associated results table are all part of one
/// ability." So the row's instructions run in the same resolution, and no player gets
/// priority between the roll and them.
///
/// When `roll.subtract` is present, that amount is subtracted after the natural roll and any
/// advantage replacement ([CR 706.2b]); if the final result is 0 or less, `roll.zero_or_less`
/// runs instead of a table row. When a row executes [`Effect::RollAgain`], the roll repeats
/// with the same die and modifiers ([CR 706.3c]).
///
/// [CR 706.2b]: https://yawgatog.com/resources/magic-rules/#R7062b
/// [CR 706.3a]: https://yawgatog.com/resources/magic-rules/#R7063a
/// [CR 706.3b]: https://yawgatog.com/resources/magic-rules/#R7063b
/// [CR 706.3c]: https://yawgatog.com/resources/magic-rules/#R7063c
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    roll: Roll,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(*roll.player) else {
        return Ok(Outcome::NOTHING);
    };
    let source = run.resolution().source();
    // A roll inside a row of another leaves alone what that row said of its own roll.
    let outer = run.take_roll_again();
    loop {
        let natural = roll_natural(run.game(), player, roll.sides)?;
        let subtract = match roll.subtract {
            Some(amount) => run.scene().value(*amount)?.max(0),
            None => 0,
        };
        let final_result = i64::from(natural) - subtract;
        let event_result = u8::try_from(final_result.max(0)).unwrap_or(u8::MAX);
        run.game().settle(Event::DieRolled {
            player,
            sides: roll.sides,
            result: event_result,
            natural,
            source,
        })?;
        let rolled = Outcome::of(Bitboard::EMPTY, u32::from(event_result))?;
        let outcome = if final_result <= 0 {
            if roll.zero_or_less.is_empty() {
                rolled
            } else {
                run.carry_out_sequence_after(rolled, roll.zero_or_less)?
            }
        } else if let Some(row) = Effect::die_row(roll.results, event_result) {
            run.carry_out_sequence_after(rolled, row.effect)?
        } else {
            rolled
        };
        if !run.take_roll_again() {
            run.set_roll_again(outer);
            return Ok(outcome);
        }
    }
}
