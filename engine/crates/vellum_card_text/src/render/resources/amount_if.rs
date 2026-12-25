//! Wording of one of two amounts.

use super::super::Ctx;
use crate::effect::Amount;

impl Ctx {
    /// One of two amounts ([`Amount::If`]) where no sentence says "instead" around it.
    pub(in crate::render) fn amount_if(&mut self, amount: Amount) -> String {
        let Amount::If {
            condition,
            then,
            otherwise,
        } = amount
        else {
            return self.amount(amount);
        };
        // The greater of an amount and a number: "2 or the greatest power among Dinosaurs you
        // control, whichever is greater".
        if let crate::Condition::Compare(left, crate::Comparison::AtLeast, right) = *condition
            && (left, right) == (*then, *otherwise)
            && matches!(right, Amount::Fixed(_))
        {
            let (then, otherwise) = (self.amount(*then), self.amount(*otherwise));
            return format!("{otherwise} or {then}, whichever is greater");
        }
        let (then, otherwise) = (self.amount(*then), self.amount(*otherwise));
        let condition = self.condition(*condition);
        format!("{then} if {condition}, or {otherwise} otherwise")
    }
}
