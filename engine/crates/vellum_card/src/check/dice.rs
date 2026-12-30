//! Checks of a die roll's results table, of "roll again" inside one and of what reads two results.

use super::{Checked, Malformed};
use crate::ability::{Ability, Behavior};
use crate::effect::{Amount, Branches, ChoiceEffect, DieResult, Effect, GroupRoll, Players};

/// Whether each "roll again" of `ability` is in the table of the roll it repeats
/// ([`Malformed::RollAgain`]), each table of a group of dice directly in what follows its roll
/// ([`Malformed::DieTable`]), and each "choose one result" right after the two dice it is about.
pub(super) const fn ability(ability: &Ability) -> Checked {
    if let Some(modal) = ability.modes() {
        let mut i = 0;
        while i < modal.modes.len() {
            if let Err(malformed) = in_place(modal.modes[i].effect) {
                return Err(malformed);
            }
            i += 1;
        }
    }
    match ability.body() {
        Behavior::Data(effect) => in_place(effect),
        Behavior::Custom(_) => Ok(()),
    }
}

const fn in_place(effect: &Effect) -> Checked {
    if misplaces(effect, Part::RollAgain) {
        Err(Malformed::RollAgain)
    } else if misplaces(effect, Part::Table) {
        Err(Malformed::DieTable)
    } else if misplaces(effect, Part::Pair) {
        Err(Malformed::NotYet(
            "results assigned anywhere but right after one player's roll of two dice with no bonus",
        ))
    } else {
        Ok(())
    }
}

/// What belongs in one place of a die roll and means nothing elsewhere.
#[derive(Clone, Copy)]
enum Part {
    /// "Roll again" ([`Effect::RollAgain`]), in a row of the roll of one die it repeats. A group
    /// of dice has none in its table.
    RollAgain,
    /// A group's results table ([`ChoiceEffect::ResultTable`]), one of the instructions of its
    /// `then` and not inside another, so that [`group`] can check that it covers every total.
    Table,
    /// "Choose one result" ([`ChoiceEffect::AssignPair`]), the first instruction after two dice of
    /// one player with no bonus, before another roll can take their place.
    Pair,
}

/// Whether `roll` leaves one player exactly two results, with no bonus that would be added to
/// their total alone.
const fn is_pair(roll: &GroupRoll) -> bool {
    matches!(roll.count, Amount::Fixed(2))
        && matches!(roll.bonus, Amount::Fixed(0))
        && !roll.highest_only
        && is_one_player(&roll.players)
}

/// Whether `players` is one player who rolls.
const fn is_one_player(players: &Players) -> bool {
    matches!(
        players,
        Players::You | Players::ThatPlayer | Players::Target(_) | Players::DefendingPlayer
    )
}

/// Whether a row of `results` has a misplaced `part`.
const fn a_row_misplaces(results: &'static [DieResult], part: Part) -> bool {
    let mut i = 0;
    while i < results.len() {
        if misplaces(&Effect::Sequence(results[i].effect), part) {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether `effect` has `part` outside the place where it belongs.
const fn misplaces(effect: &Effect, part: Part) -> bool {
    match (effect, part) {
        (Effect::RollAgain, Part::RollAgain)
        | (Effect::Choice(ChoiceEffect::ResultTable(_)), Part::Table)
        | (Effect::Choice(ChoiceEffect::AssignPair { .. }), Part::Pair) => return true,
        (Effect::Choice(ChoiceEffect::ResultTable(results)), Part::RollAgain | Part::Pair) => {
            return a_row_misplaces(results, part);
        }
        (Effect::Choice(ChoiceEffect::RollGroup(crate::GroupRoll { then, .. })), Part::Table) => {
            let mut i = 0;
            while i < then.len() {
                let misplaced = if let Effect::Choice(ChoiceEffect::ResultTable(rows)) = &then[i] {
                    a_row_misplaces(rows, part)
                } else {
                    misplaces(&then[i], part)
                };
                if misplaced {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        (Effect::Choice(ChoiceEffect::RollGroup(roll)), Part::Pair) if is_pair(roll) => {
            if let [
                Effect::Choice(ChoiceEffect::AssignPair { first, other }),
                rest @ ..,
            ] = roll.then
            {
                return misplaces(first, part)
                    || misplaces(other, part)
                    || misplaces(&Effect::Sequence(rest), part);
            }
        }
        (Effect::RollDie(roll), Part::Table | Part::Pair) => {
            return misplaces(&Effect::Sequence(roll.zero_or_less), part)
                || a_row_misplaces(roll.results, part);
        }
        _ => {}
    }
    match effect.branches() {
        Branches::Sequence(effects) | Branches::OneOf(effects) => {
            let mut i = 0;
            while i < effects.len() {
                if misplaces(&effects[i], part) {
                    return true;
                }
                i += 1;
            }
            false
        }
        Branches::If {
            then, otherwise, ..
        } => {
            misplaces(then, part)
                || match otherwise {
                    Some(otherwise) => misplaces(otherwise, part),
                    None => false,
                }
        }
        Branches::Repeat { body, action, .. } => {
            misplaces(body, part)
                || match action {
                    Some(action) => misplaces(action, part),
                    None => false,
                }
        }
        Branches::FirstWilling(accept, decline) => {
            misplaces(accept, part) || misplaces(decline, part)
        }
        Branches::May(effect)
        | Branches::Within(effect)
        | Branches::Unless(effect, _)
        | Branches::ForEachPlayer(effect)
        | Branches::ForEachObject(effect) => misplaces(effect, part),
        Branches::Flips([won, lost, all]) => {
            misplaces(won, part) || misplaces(lost, part) || misplaces(all, part)
        }
        Branches::Table(..) | Branches::Single => false,
    }
}

/// Whether a results table covers each result of a `sides`-sided die once, its rows in
/// order ([`Malformed::DieTable`]). An empty table reads the result later, so it passes.
///
/// A roll of several dice has tally rows alone, or none where only triggers read it, and no amount to subtract; a roll of one die
/// has no tally row.
pub(super) const fn die_table(roll: &crate::Roll) -> Result<(), Malformed> {
    let (sides, results) = (roll.sides, roll.results);
    if sides == 0 {
        return Err(Malformed::DieTable);
    }
    let mut i = 0;
    while i < results.len() {
        if results[i].is_tally() != roll.dice.is_some()
            || (results[i].times.is_some() && results[i].high > sides)
        {
            return Err(Malformed::DieTable);
        }
        i += 1;
    }
    if roll.dice.is_some() {
        // The kernel counts several dice by face (`vellum_kernel::chance::MOST_FACES`).
        return if sides > 20 || roll.subtract.is_some() || !roll.zero_or_less.is_empty() {
            Err(Malformed::DieTable)
        } else {
            Ok(())
        };
    }
    if results.is_empty() {
        return Ok(());
    }
    if rows(results).is_err() {
        return Err(Malformed::DieTable);
    }
    reaches(results, sides)
}

/// Whether the rows of a table read one result each and cover the results from 1 in order.
pub(super) const fn rows(results: &[DieResult]) -> Checked {
    if results.is_empty() {
        return Err(Malformed::DieTable);
    }
    let mut next = 1;
    let mut i = 0;
    while i < results.len() {
        let row = results[i];
        if row.is_tally() || row.low != next || row.high < row.low {
            return Err(Malformed::DieTable);
        }
        // Nothing follows a row with no upper end.
        if row.high == u8::MAX && i + 1 < results.len() {
            return Err(Malformed::DieTable);
        }
        next = row.high.wrapping_add(1);
        i += 1;
    }
    Ok(())
}

/// Whether the last of these [`rows`] starts on the die and ends at its highest face, or has no
/// upper end.
const fn reaches(results: &[DieResult], sides: u8) -> Checked {
    let last = results[results.len() - 1];
    if last.low <= sides && (last.high == sides || last.high == u8::MAX) {
        Ok(())
    } else {
        Err(Malformed::DieTable)
    }
}

/// Whether a group of `count` dice with `sides` faces can be rolled
/// ([`crate::ChoiceEffect::RollGroup`]). The kernel counts several dice by face
/// (`vellum_kernel::chance::MOST_FACES`), and the record of one resolution has room for the counts of
/// one player, so several players each retain one die.
///
/// A results table in `then` covers every total the group can come to: with a bonus, or the sum of
/// several dice, its last row has no upper end.
pub(super) const fn group(
    players: &Players,
    (count, sides, highest_only): (&Amount, u8, bool),
    bonus: &Amount,
    then: &[Effect],
) -> Checked {
    let one_die = matches!(count, Amount::Fixed(1));
    if sides == 0 || (sides > 20 && !one_die && !highest_only) {
        return Err(Malformed::DieTable);
    }
    if !is_one_player(players) && !one_die && !highest_only {
        return Err(Malformed::NotYet(
            "a group of several dice kept by anyone but one player",
        ));
    }
    let past_the_die = !matches!(bonus, Amount::Fixed(0)) || !(one_die || highest_only);
    let mut i = 0;
    while i < then.len() {
        if let Effect::Choice(ChoiceEffect::ResultTable(results)) = then[i] {
            let highest = if past_the_die { u8::MAX } else { sides };
            if rows(results).is_err() || reaches(results, highest).is_err() {
                return Err(Malformed::DieTable);
            }
        }
        i += 1;
    }
    Ok(())
}
