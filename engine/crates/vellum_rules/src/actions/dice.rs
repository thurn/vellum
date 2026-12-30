//! Rolling a die (see [CR 706](https://yawgatog.com/resources/magic-rules/#R706)).
//!
//! Implements: CR 706.1, CR 706.2, CR 706.3, CR 706.6

use vellum_card::{Amount, ChoiceEffect, DieResult, Effect, Players, Prompt, Purpose, Roll};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::chance;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{DieGroup, Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::chance::extra_dice_ignore_lowest;
use crate::replacement::event::Event;
use crate::state::ObjectRef;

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
    if let Some(dice) = roll.dice {
        return several(run, player, source, *dice, roll);
    }
    // A roll inside a row of another leaves alone what that row said of its own roll.
    let outer = run.take_roll_again();
    loop {
        let natural = roll_natural(run.game(), player, roll.sides)?;
        let subtract = match roll.subtract {
            Some(amount) => run.scene().value(*amount)?.max(0),
            None => 0,
        };
        let final_result = i64::from(natural) - subtract;
        // No row starts past 255, so a higher result is in the row that 255 is in.
        let in_table = u8::try_from(final_result.max(0)).unwrap_or(u8::MAX);
        let row = (final_result > 0)
            .then(|| Effect::die_row(roll.results, in_table))
            .flatten();
        let rolled = Event::DieRolled {
            player,
            sides: roll.sides,
            result: final_result,
            natural,
            result_row: row.map(|row| [row.low, row.high]),
            source,
            leads: true,
        };
        settle_die(run.game(), player, final_result, rolled)?;
        rolled_dice(run, player, final_result)?;
        run.keep_die_result(final_result);
        let rolled = Outcome::of(Bitboard::EMPTY, u32::from(in_table))?;
        let group = DieGroup::of(vec![final_result]);
        let outcome = if final_result <= 0 {
            if roll.zero_or_less.is_empty() {
                rolled
            } else {
                run.after_dice(group, rolled, roll.zero_or_less)?
            }
        } else if let Some(row) = row {
            run.after_dice(group, rolled, row.effect)?
        } else {
            rolled
        };
        if !run.take_roll_again() {
            run.set_roll_again(outer);
            return Ok(outcome);
        }
    }
}

/// Settles `rolled`, the event of one die `player` kept with the final `result`, after counting it for what asks
/// about the dice of the turn ([`vellum_card::Tally::DiceRolled`],
/// [`vellum_card::Tally::RolledValue`]), so that whatever triggers on the die finds it counted. A
/// die ignored never comes here (see [CR 706.6]): "that roll is considered to have never happened."
/// A game with no card that asks pays one test.
///
/// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
#[inline]
fn settle_die<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    result: i64,
    rolled: Event<L>,
) -> Result<(), Full> {
    if game.table.tallies().notes_dice() {
        game.state.count_die(game.table, player, result)?;
        // A static ability may read the count: "as long as you've rolled three or more dice".
        crate::continuous::layers::rederive(game.state, game.table)?;
    }
    game.settle(rolled)?;
    Ok(())
}

/// `player` has rolled one or more dice at one time, each settled
/// ([`crate::stack::trigger::rolled`]), and those they kept came to `total`.
#[inline]
fn rolled_dice<L: Layout>(run: &mut Run<'_, '_, L>, player: Seat, total: i64) -> Result<(), Full> {
    let game = run.game();
    crate::stack::trigger::rolled(game.state, game.table, player, total)
}

/// The most dice one instruction rolls. A card may name any X ("If X is a very large number,
/// you may be required to roll more dice than you physically can"), and a game with unbounded
/// mana must still finish resolving.
const MOST_DICE: i64 = 10_000;

/// "Roll X six-sided dice. For each odd result, ...": the dice are rolled together, then each
/// tally row runs once, with "that many" the number of results it counts ([CR 706.3b]). "If you
/// rolled 6 exactly seven times" is a row that runs only for that number ([`rolled_exactly`]). An
/// effect that ignores a lowest roll adds its die to the whole roll, not to each die of it
/// ([CR 706.6]): "If a player is instructed to ignore a roll, that roll is considered to have
/// never happened." The die dropped is never settled, so nothing triggers on it.
///
/// [`rolled_exactly`]: vellum_card::prelude::rolled_exactly
/// [CR 706.3b]: https://yawgatog.com/resources/magic-rules/#R7063b
/// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
#[cold]
#[inline(never)]
fn several<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    source: Option<ObjectRef<L>>,
    dice: Amount,
    roll: Roll,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().value(dice)?.clamp(0, MOST_DICE);
    if count == 0 {
        return Ok(Outcome::NOTHING);
    }
    let extra = extra_dice_ignore_lowest(run.game(), player)?;
    let count = u16::try_from(count).map_err(|_| Full::here())?;
    let game = run.game();
    let faces = chance::roll_several(game.state, game.sink, player, roll.sides, count, extra)?;
    // Highest first, so that the die that leads has the highest result: "if any of those
    // results was 10 or higher" reads it.
    let mut leads = true;
    for (result, &shown) in (1..=roll.sides).zip(&faces).rev() {
        for _ in 0..shown {
            let rolled = Event::DieRolled {
                player,
                sides: roll.sides,
                result: result.into(),
                natural: result,
                result_row: None,
                source,
                leads,
            };
            settle_die(run.game(), player, result.into(), rolled)?;
            leads = false;
        }
    }
    let total = ((1..=roll.sides).zip(&faces))
        .map(|(result, &shown)| i64::from(result) * i64::from(shown))
        .sum();
    rolled_dice(run, player, total)?;
    let results = ((1..=roll.sides).zip(&faces))
        .flat_map(|(result, &shown)| std::iter::repeat_n(i64::from(result), shown.into()))
        .collect();
    let group = DieGroup::of(results);
    let mut outcome = Outcome::NOTHING;
    for row in roll.results {
        let tally: u32 = ((1..=roll.sides).zip(&faces))
            .filter(|&(result, _)| row.counts(result))
            .map(|(_, &shown)| u32::from(shown))
            .sum();
        if tally > 0 && row.times.is_none_or(|times| tally == u32::from(times)) {
            let counted = Outcome::of(Bitboard::EMPTY, tally)?;
            outcome = run.after_dice(group, counted, row.effect)?;
        }
    }
    Ok(outcome)
}

/// [`ChoiceEffect::RollGroup`](vellum_card::ChoiceEffect::RollGroup): "Each player rolls a d20.
/// If one or more opponents had the highest result, ...". Every die of every player is rolled
/// before anything is done about one (see [CR 101.4]), and `then` runs in the same resolution
/// ([CR 706.3b]). `bonus` is "modifiers to the roll which add to or subtract from the natural
/// result" ([CR 706.2]), added once to each player's group. A die ignored is never settled, so
/// nothing triggers on it ([CR 706.6]).
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
/// [CR 706.3b]: https://yawgatog.com/resources/magic-rules/#R7063b
/// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
#[cold]
#[inline(never)]
pub(crate) fn group<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    (count, sides, highest_only): (Amount, u8, bool),
    bonus: Amount,
    then: &'static [Effect],
) -> Result<Outcome<L>, Stop> {
    let source = run.resolution().source();
    let count = run.scene().value(count)?.clamp(0, MOST_DICE);
    let bonus = run.scene().value(bonus)?;
    let ordered_pair = matches!(
        then.first(),
        Some(Effect::Choice(ChoiceEffect::AssignPair { .. }))
    );
    let mut groups = Vec::new();
    if count > 0 {
        for player in run.in_turn_order(players) {
            let kept = retained(
                run.game(),
                player,
                (count, sides),
                highest_only,
                ordered_pair,
            )?;
            groups.push((player, kept));
        }
    }
    let pair = match groups.as_slice() {
        [(_, kept)] => <[u8; 2]>::try_from(kept.as_slice()).ok(),
        _ => None,
    };
    let mut highest = 0;
    let mut rollers = PlayerSet::NOBODY;
    let mut total = 0;
    let mut results = Vec::new();
    for (player, kept) in groups {
        let sum = kept.iter().map(|&natural| i64::from(natural)).sum::<i64>() + bonus;
        total = total.max(sum);
        let modified = if kept.len() == 1 { bonus } else { 0 };
        let lead = usize::from(ordered_pair && kept[0] < kept[1]);
        for (place, &natural) in kept.iter().enumerate() {
            let result = i64::from(natural) + modified;
            let rolled = Event::DieRolled {
                player,
                sides,
                result,
                natural,
                result_row: None,
                source,
                // "If any of those results was 10 or higher" reads the highest retained die.
                leads: place == lead,
            };
            settle_die(run.game(), player, result, rolled)?;
            results.push(result);
        }
        rolled_dice(run, player, sum)?;
        // The bonus is the same for every player, so the natural results rank them.
        let best = kept.get(lead).copied().unwrap_or(0);
        if best > highest {
            highest = best;
            rollers = PlayerSet::NOBODY;
        }
        if best == highest {
            rollers.insert(player);
        }
    }
    run.keep_highest_rollers(rollers);
    run.keep_rolled_pair(pair);
    let total = u32::try_from(total).unwrap_or(u32::MAX);
    run.keep_rolled(total);
    let rolled = Outcome::of(Bitboard::EMPTY, total)?;
    run.after_dice(DieGroup::of(results), rolled, then)
}

/// [`ChoiceEffect::ResultTable`](vellum_card::ChoiceEffect::ResultTable): the row that holds the
/// total of the last group rolled in this resolution ([CR 706.3a]): "Each one means 'If the result
/// was in this range, [effect].'" That total is what the instruction added to the natural result
/// too ([CR 706.2]), so it may be past the die's highest face, and a total of 0 is in no row.
///
/// [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062
/// [CR 706.3a]: https://yawgatog.com/resources/magic-rules/#R7063a
#[cold]
#[inline(never)]
pub(crate) fn table<L: Layout>(
    run: &mut Run<'_, '_, L>,
    results: &'static [DieResult],
) -> Result<Outcome<L>, Stop> {
    let total = run.rolled();
    let rolled = Outcome::of(Bitboard::EMPTY, total)?;
    match Effect::die_row(results, u8::try_from(total).unwrap_or(u8::MAX)) {
        Some(row) => run.carry_out_sequence_after(rolled, row.effect),
        None => Ok(rolled),
    }
}

/// [`ChoiceEffect::AssignPair`](vellum_card::ChoiceEffect::AssignPair): "Choose one result." The
/// controller chooses it as the instruction is reached (see CR 608.2d), after what triggers on the
/// dice has triggered. `first` reads the chosen result as "that many" and then `other` reads the
/// other one, whatever `first` came to. Two equal results leave nothing to choose, so nobody is
/// asked. Everyone learns the choice as it is made.
#[cold]
#[inline(never)]
pub(crate) fn assign_pair<L: Layout>(
    run: &mut Run<'_, '_, L>,
    first: &'static Effect,
    other: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let Some(pair) = run.take_rolled_pair() else {
        return Ok(Outcome::NOTHING);
    };
    let [left, right] = pair;
    let (chosen, rest) = if left == right {
        (left, right)
    } else {
        let Some(player) = run.chooser(Players::You) else {
            return Ok(Outcome::NOTHING);
        };
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::OneOf);
        let chosen = choices::number_among(game, resolution, player, pair, prompt)?;
        let rest = if chosen == left { right } else { left };
        run.game().sink.note(Event::DiceAssigned {
            player,
            first: chosen,
            other: rest,
        });
        (chosen, rest)
    };
    for (result, effect) in [(chosen, first), (rest, other)] {
        run.carry_out_after(Outcome::of(Bitboard::EMPTY, u32::from(result))?, effect)?;
    }
    Ok(run.outcome())
}

/// `player` rolls `count` dice with `sides` faces at one time, outside an effect's instructions: as
/// a cost is paid or as a permanent enters. Returns the total of the dice they keep. Each die kept
/// is an event of its own, for what triggers on a roll. With no dice nothing is rolled, so nothing
/// triggers.
#[cold]
#[inline(never)]
pub(crate) fn total<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    source: Option<ObjectRef<L>>,
    (count, sides): (u64, u8),
) -> Result<u32, Full> {
    let count = i64::try_from(count).unwrap_or(MOST_DICE).min(MOST_DICE);
    if count == 0 {
        return Ok(0);
    }
    let mut total = 0;
    // The highest first, so that the die that leads has the highest result.
    for (place, natural) in
        (retained(game, player, (count, sides), false, false)?.into_iter()).enumerate()
    {
        total += u32::from(natural);
        let rolled = Event::DieRolled {
            player,
            sides,
            result: natural.into(),
            natural,
            result_row: None,
            source,
            leads: place == 0,
        };
        settle_die(game, player, natural.into(), rolled)?;
    }
    crate::stack::trigger::rolled(game.state, game.table, player, i64::from(total))?;
    Ok(total)
}

/// The natural results `player` retains of `count` dice with `sides` faces rolled at one time, the
/// highest first, except when the next instruction assigns the two results in draw order.
/// An effect may have the player ignore the lowest dice ([CR 706.6]).
///
/// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
fn retained<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    (count, sides): (i64, u8),
    highest_only: bool,
    ordered_pair: bool,
) -> Result<Vec<u8>, Full> {
    let extra = extra_dice_ignore_lowest(game, player)?;
    if ordered_pair {
        return Ok(chance::roll_pair(game.state, game.sink, player, sides, extra)?.into());
    }
    if highest_only || count == 1 {
        let ignored = u8::try_from(count - 1 + i64::from(extra)).unwrap_or(u8::MAX);
        return Ok(vec![chance::roll(
            game.state, game.sink, player, sides, ignored,
        )?]);
    }
    let count = u16::try_from(count).map_err(|_| Full::here())?;
    let faces = chance::roll_several(game.state, game.sink, player, sides, count, extra)?;
    Ok(((1..=sides).zip(&faces).rev())
        .flat_map(|(result, &shown)| std::iter::repeat_n(result, usize::from(shown)))
        .collect())
}
