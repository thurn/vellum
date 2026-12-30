//! Checks of a die roll's results table, and of "roll again" inside one.

use super::{Checked, Malformed};
use crate::ability::{Ability, Behavior};
use crate::effect::{Amount, Branches, Effect, Players};

/// Whether each "roll again" of `ability` is in the table of the roll it repeats
/// ([`Malformed::RollAgain`]).
pub(super) const fn ability(ability: &Ability) -> Checked {
    if let Some(modal) = ability.modes() {
        let mut i = 0;
        while i < modal.modes.len() {
            if rolls_nothing_again(modal.modes[i].effect) {
                return Err(Malformed::RollAgain);
            }
            i += 1;
        }
    }
    match ability.body() {
        Behavior::Data(effect) if rolls_nothing_again(effect) => Err(Malformed::RollAgain),
        Behavior::Data(_) | Behavior::Custom(_) => Ok(()),
    }
}

/// Whether `effect` says "roll again" outside every results table.
const fn rolls_nothing_again(effect: &Effect) -> bool {
    if matches!(effect, Effect::RollAgain) {
        return true;
    }
    match effect.branches() {
        Branches::Sequence(effects) | Branches::OneOf(effects) => {
            let mut i = 0;
            while i < effects.len() {
                if rolls_nothing_again(&effects[i]) {
                    return true;
                }
                i += 1;
            }
            false
        }
        Branches::If {
            then, otherwise, ..
        } => {
            rolls_nothing_again(then)
                || match otherwise {
                    Some(otherwise) => rolls_nothing_again(otherwise),
                    None => false,
                }
        }
        Branches::Repeat { body, action, .. } => {
            rolls_nothing_again(body)
                || match action {
                    Some(action) => rolls_nothing_again(action),
                    None => false,
                }
        }
        Branches::FirstWilling(accept, decline) => {
            rolls_nothing_again(accept) || rolls_nothing_again(decline)
        }
        Branches::May(effect)
        | Branches::Within(effect)
        | Branches::Unless(effect, _)
        | Branches::ForEachPlayer(effect)
        | Branches::ForEachObject(effect) => rolls_nothing_again(effect),
        Branches::Flips([won, lost, all]) => {
            rolls_nothing_again(won) || rolls_nothing_again(lost) || rolls_nothing_again(all)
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
    let mut next = 1;
    let mut i = 0;
    while i < results.len() {
        let row = results[i];
        if row.low != next || row.high < row.low || (row.high > sides && row.high != u8::MAX) {
            return Err(Malformed::DieTable);
        }
        // Nothing follows a row with no upper end.
        if row.high == u8::MAX && i + 1 < results.len() {
            return Err(Malformed::DieTable);
        }
        next = row.high.wrapping_add(1);
        i += 1;
    }
    if results[results.len() - 1].high >= sides {
        Ok(())
    } else {
        Err(Malformed::DieTable)
    }
}

/// Whether a group of `count` dice with `sides` faces can be rolled
/// ([`crate::ChoiceEffect::RollGroup`]). The kernel counts several dice by face
/// (`vellum_kernel::chance::MOST_FACES`), and the record of one resolution has room for the counts of
/// one player, so several players each retain one die.
pub(super) const fn group(
    players: &Players,
    (count, sides, highest_only): (&Amount, u8, bool),
) -> Checked {
    let one_die = matches!(count, Amount::Fixed(1));
    if sides == 0 || (sides > 20 && !one_die && !highest_only) {
        return Err(Malformed::DieTable);
    }
    let one_player = matches!(
        players,
        Players::You | Players::ThatPlayer | Players::Target(_) | Players::DefendingPlayer
    );
    if !one_player && !one_die && !highest_only {
        return Err(Malformed::NotYet(
            "a group of several dice kept by anyone but one player",
        ));
    }
    Ok(())
}
