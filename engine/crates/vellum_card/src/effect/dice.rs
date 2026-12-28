//! Rolling dice and their results table ([`Effect::RollDie`]).

use super::{Amount, Effect, Players};
use crate::{Replaced, Replacement, Rewrite};

/// [`Effect::RollDie`]: "[player] rolls a d[sides]." and its results table, all one ability
/// (see CR 706.3b). An empty table is a roll whose result only a later instruction reads.
/// With `subtract`, that amount is subtracted from the natural result (CR 706.2b); if the
/// final result is 0 or less, `zero_or_less` runs instead of any table row.
#[derive(Clone, Copy, Debug)]
pub struct Roll {
    pub player: &'static Players,
    /// "Roll X six-sided dice": how many, for a roll whose rows are tallies
    /// ([`DieResult::each`]). `None` rolls one die and reads its result against the table.
    pub dice: Option<&'static Amount>,
    pub sides: u8,
    /// Optional amount subtracted from the natural roll (CR 706.2b).
    pub subtract: Option<&'static Amount>,
    /// Instructions run if the modified result is 0 or less.
    pub zero_or_less: &'static [Effect],
    /// The table's rows, in order from the lowest result.
    pub results: &'static [DieResult],
}

impl Roll {
    /// The amount the roll itself reads: how many dice, or what is subtracted from one. No
    /// roll has both (see `check::dice::die_table`).
    pub(crate) const fn amount(&self) -> Option<&'static Amount> {
        match self.dice {
            Some(_) => self.dice,
            None => self.subtract,
        }
    }
}

/// One row of a results table ([CR 706.3a]): "Each list item or striation includes possible
/// results and an effect associated with those results ... Each one means 'If the result was
/// in this range, [effect].'" A row printed "N1—N2" covers `low` to `high`, both included,
/// and a row printed "N+" has no upper end, so its `high` is `u8::MAX` ([`row_up`]).
///
/// [CR 706.3a]: https://yawgatog.com/resources/magic-rules/#R7063a
#[derive(Clone, Copy, Debug)]
pub struct DieResult {
    pub low: u8,
    pub high: u8,
    /// "For each odd result": the row runs once if any die kept is of this parity, with
    /// "that many" being how many are. `None` is a row of a table, read by its range.
    pub each: Option<Parity>,
    /// What the row does, in order.
    pub effect: &'static [Effect],
}

/// Which results of several dice a tally row counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Parity {
    Odd,
    Even,
}

impl Parity {
    /// Whether `result` is of this parity.
    pub const fn counts(self, result: u8) -> bool {
        (result % 2 == 1) == matches!(self, Parity::Odd)
    }
}

impl DieResult {
    /// Whether a roll of `result` falls in this row.
    pub const fn holds(&self, result: u8) -> bool {
        self.low <= result && result <= self.high
    }
}

/// [`DieResult`]: "[low]—[high] | [effect]".
pub const fn row(low: u8, high: u8, effect: &'static [Effect]) -> DieResult {
    DieResult {
        low,
        high,
        each: None,
        effect,
    }
}

/// [`DieResult`]: "[low]+ | [effect]", a row with no upper end.
pub const fn row_up(low: u8, effect: &'static [Effect]) -> DieResult {
    DieResult {
        low,
        high: u8::MAX,
        each: None,
        effect,
    }
}

/// [`DieResult`]: "For each odd result, [effect].", where [effect] is written with
/// [`Amount::ThatMany`] for how many results are odd.
pub const fn each_odd(effect: &'static [Effect]) -> DieResult {
    tally(Parity::Odd, effect)
}

/// [`DieResult`]: "For each even result, [effect].", as [`each_odd`].
pub const fn each_even(effect: &'static [Effect]) -> DieResult {
    tally(Parity::Even, effect)
}

const fn tally(parity: Parity, effect: &'static [Effect]) -> DieResult {
    DieResult {
        low: 1,
        high: u8::MAX,
        each: Some(parity),
        effect,
    }
}

impl Effect {
    /// "Roll a d[sides]." and its results table, rolled by the ability's controller, as
    /// Arcane Investigator, Delina, Wild Mage and Component Pouch say:
    /// `Effect::roll_d(20, &[row(1, 9, &[...]), row(10, 20, &[...])])`.
    pub const fn roll_d(sides: u8, results: &'static [DieResult]) -> Effect {
        Effect::RollDie(crate::Roll {
            player: &Players::You,
            dice: None,
            sides,
            subtract: None,
            zero_or_less: &[],
            results,
        })
    }

    /// "Roll a d[sides] and subtract [subtract]. If the result is 0 or less, `zero_or_less`."
    /// followed by its results table (CR 706.2b), as The Deck of Many Things says.
    pub const fn roll_d_minus(
        sides: u8,
        subtract: &'static Amount,
        zero_or_less: &'static [Effect],
        results: &'static [DieResult],
    ) -> Effect {
        Effect::RollDie(crate::Roll {
            player: &Players::You,
            dice: None,
            sides,
            subtract: Some(subtract),
            zero_or_less,
            results,
        })
    }

    /// "Roll [dice] d[sides]." and what each result does, as Clown Car says:
    /// `Effect::roll_dice(&Amount::X, 6, &[each_odd(&[...]), each_even(&[...])])`.
    pub const fn roll_dice(
        dice: &'static Amount,
        sides: u8,
        results: &'static [DieResult],
    ) -> Effect {
        Effect::RollDie(crate::Roll {
            player: &Players::You,
            dice: Some(dice),
            sides,
            subtract: None,
            zero_or_less: &[],
            results,
        })
    }

    /// The row of `results` a roll of `result` falls in, if any.
    pub fn die_row(results: &'static [DieResult], result: u8) -> Option<&'static DieResult> {
        results.iter().find(|row| row.holds(result))
    }
}

impl Replacement {
    /// "If [players] would roll one or more dice, instead roll that many dice plus one and
    /// ignore the lowest roll." (CR 706.6): Barbarian Class and Pixie Guide.
    pub const fn roll_die_advantage(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::RollDie(players),
            rewrite: Rewrite::ExtraDieIgnoreLowest,
        }
    }
}
