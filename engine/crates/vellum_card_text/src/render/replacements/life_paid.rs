//! The words of a permanent that pays life as it enters.

use crate::effect::Amount;
use crate::render::Ctx;

impl Ctx {
    /// "As this creature enters, pay any amount of life. The amount you pay can't be more than the
    /// total number of white nontoken permanents your opponents control plus the total number of
    /// white cards in their graveyards."
    pub(super) fn pay_life_up_to(&mut self, most: Amount) -> Vec<String> {
        let most = if let Amount::Sum(&one, &other) = most {
            // All opponents count together: "permanents your opponents control".
            let one =
                (self.amount(one)).replacen("an opponent controls", "your opponents control", 1);
            let mut other = self.amount(other);
            if one.contains("your opponents") {
                other = other.replacen("your opponents' ", "their ", 1);
            }
            format!("{one} plus {other}").replace("the number of", "the total number of")
        } else {
            self.amount(most)
        };
        vec![
            format!("as {} enters, pay any amount of life", self.this),
            format!("the amount you pay can't be more than {most}"),
        ]
    }
}
