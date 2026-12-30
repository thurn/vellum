//! What a condition says of the mana spent to activate its ability.

use super::Ctx;
use crate::{Amount, Comparison};

impl Ctx {
    /// "Exactly three", "three or more", and whether it is exactly one.
    fn compared(&mut self, comparison: Comparison, count: Amount) -> (String, bool) {
        let (n, one) = match count {
            Amount::Fixed(n) => (super::super::words::number(n), n == 1),
            other => (self.amount(other), false),
        };
        let many = match comparison {
            Comparison::Equal => format!("exactly {n}"),
            Comparison::AtLeast => format!("{n} or more"),
            Comparison::AtMost => format!("{n} or fewer"),
            Comparison::MoreThan => format!("more than {n}"),
            Comparison::LessThan => format!("fewer than {n}"),
            Comparison::Prime => "a prime number of".to_owned(),
        };
        (many, one && comparison == Comparison::Equal)
    }

    /// "It was crewed by exactly two creatures" ([`PaidAmount::CrewPaymentCount`]).
    pub(super) fn crewed_by(&mut self, comparison: Comparison, count: Amount) -> String {
        let (many, one) = self.compared(comparison, count);
        let creatures = if one { "creature" } else { "creatures" };
        format!("it was crewed by {many} {creatures}")
    }

    /// "Exactly three colors of mana were spent to activate this ability", and "three or more".
    pub(super) fn activation_colors(&mut self, comparison: Comparison, count: Amount) -> String {
        let (many, one) = self.compared(comparison, count);
        let (colors, were) = if one {
            ("color", "was")
        } else {
            ("colors", "were")
        };
        format!("{many} {colors} of mana {were} spent to activate this ability")
    }
}
