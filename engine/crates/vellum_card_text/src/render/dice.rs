//! Die rolls and their results tables.

use super::Ctx;
use crate::effect::{Effect, Roll};

/// "Whenever you roll one or more dice", or with a `natural` result, "when you roll a natural 20".
/// `rolls` is who rolls and the verb: "you roll".
pub(super) fn rolled(rolls: &str, natural: Option<u8>) -> String {
    match natural {
        Some(n) => format!("when {rolls} a natural {n}"),
        None => format!("whenever {rolls} one or more dice"),
    }
}

impl Ctx {
    /// "Roll a d20." and then its results table a row to a line, as the card prints it:
    /// "1—9 | Draw a card." (see CR 706.3a), with "N+" for a row with no upper end.
    pub(super) fn roll_die(&mut self, roll: Roll) -> String {
        let Roll {
            player,
            sides,
            subtract,
            zero_or_less,
            results,
        } = roll;
        let mut text = self.clause(*player, ("roll", "rolls"), |_| format!("a d{sides}"));
        if let Some(amount) = subtract {
            text.push_str(" and subtract ");
            text.push_str(&self.amount(*amount));
        }
        if !zero_or_less.is_empty() {
            let clauses = self.effect(&Effect::Sequence(zero_or_less));
            text.push_str(". If the result is 0 or less, ");
            text.push_str(&clauses.join(". "));
        }
        if results.is_empty() {
            return text;
        }
        if !text.ends_with('.') {
            text.push('.');
        }
        for row in results {
            let range = match (row.low, row.high) {
                (low, u8::MAX) => format!("{low}+"),
                (low, high) if low == high => low.to_string(),
                (low, high) => format!("{low}\u{2014}{high}"),
            };
            let effect = super::abilities::sentences(&self.effect(&Effect::Sequence(row.effect)));
            for part in ["\n", &range, " | ", &effect] {
                text.push_str(part);
            }
        }
        text
    }
}
