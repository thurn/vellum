//! "Empower Jace N" with its reminder text.

use super::Ctx;
use crate::effect::{Amount, Players};

impl Ctx {
    /// "Empower Jace 6. (Put six loyalty counters on a Jace token you control. If you don't
    /// control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and
    /// "[−3]: Draw a card.")": the count as a numeral, and in the reminder spelled out.
    /// Of something counted, "empower Jace X, where X is the number of Islands you control".
    pub(super) fn empower_jace(&mut self, count: Amount) -> String {
        let clause = self.clause(
            Players::You,
            ("empower Jace", "empowers Jace"),
            |c| match count {
                Amount::Fixed(_) | Amount::X => c.amount(count),
                _ => format!("X, where X is {}", c.amount(count)),
            },
        );
        let counters = match count {
            Amount::Fixed(1) => "a loyalty counter".to_owned(),
            Amount::Fixed(n) => format!("{} loyalty counters", super::words::number(n)),
            _ => "X loyalty counters".to_owned(),
        };
        format!(
            "{clause}. (Put {counters} on a Jace token you control. If you don't control one, \
             first create a blue Jace planeswalker token with \"[−1]: Surveil 1\" and \"[−3]: \
             Draw a card.\")"
        )
    }
}
