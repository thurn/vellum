//! Rolling a die and its results table ([`Effect::RollDie`]).

use super::{Amount, Effect, Players};
use crate::{Replaced, Replacement, Rewrite};

/// [`Effect::RollDie`]: "[player] rolls a d[sides]." and its results table, all one ability
/// (see CR 706.3b). An empty table is a roll whose result only a later instruction reads.
/// With `subtract`, that amount is subtracted from the natural result (CR 706.2b); if the
/// final result is 0 or less, `zero_or_less` runs instead of any table row.
#[derive(Clone, Copy, Debug)]
pub struct Roll {
    pub player: &'static Players,
    pub sides: u8,
    /// Optional amount subtracted from the natural roll (CR 706.2b).
    pub subtract: Option<&'static Amount>,
    /// Instructions run if the modified result is 0 or less.
    pub zero_or_less: &'static [Effect],
    /// The table's rows, in order from the lowest result.
    pub results: &'static [DieResult],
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
    /// What the row does, in order.
    pub effect: &'static [Effect],
}

impl DieResult {
    /// Whether a roll of `result` falls in this row.
    pub const fn holds(&self, result: u8) -> bool {
        self.low <= result && result <= self.high
    }
}

/// [`DieResult`]: "[low]—[high] | [effect]".
pub const fn row(low: u8, high: u8, effect: &'static [Effect]) -> DieResult {
    DieResult { low, high, effect }
}

/// [`DieResult`]: "[low]+ | [effect]", a row with no upper end.
pub const fn row_up(low: u8, effect: &'static [Effect]) -> DieResult {
    DieResult {
        low,
        high: u8::MAX,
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
            sides,
            subtract: Some(subtract),
            zero_or_less,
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
