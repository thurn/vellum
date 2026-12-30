//! A base power, a base toughness, or both, that an effect sets.

use super::Ctx;
use crate::effect::{Amount, Objects, Players};

impl Ctx {
    /// "Base power 4", or the amount in words when it is not a number
    /// ([CR 613.4b](https://yawgatog.com/resources/magic-rules/#R6134b)).
    pub(super) fn base_power(&mut self, power: Amount) -> String {
        if let Amount::Fixed(p) = power {
            format!("base power {p}")
        } else {
            format!("base power equal to {}", self.amount(power))
        }
    }

    /// "Base toughness 1", or the amount in words when it is not a number
    /// ([CR 613.4b](https://yawgatog.com/resources/magic-rules/#R6134b)).
    pub(super) fn base_toughness(&mut self, toughness: Amount) -> String {
        if let Amount::Fixed(t) = toughness {
            format!("base toughness {t}")
        } else {
            format!("base toughness equal to {}", self.amount(toughness))
        }
    }

    /// "Base power and toughness 1/1", or the amounts in words when either is not a number
    /// ([CR 613.4b](https://yawgatog.com/resources/magic-rules/#R6134b)).
    pub(super) fn base_pt(&mut self, power: Amount, toughness: Amount) -> String {
        match (power, toughness) {
            (Amount::Fixed(p), Amount::Fixed(t)) => format!("base power and toughness {p}/{t}"),
            // "Base power and toughness X/X".
            (Amount::X, Amount::X) => "base power and toughness X/X".to_owned(),
            (Amount::Life(Players::You), Amount::Life(Players::You)) => {
                "base power and toughness X/X, where X is your life total".to_owned()
            }
            // "X/X, where X is ...", of an ability that calls its amount X.
            (p, t) if p == t && self.where_x && self.says_x(p) => {
                "base power and toughness X/X".to_owned()
            }
            (p @ Amount::Count(Objects::And(..)), t) if p == t => format!(
                "base power and toughness X/X, where X is {}",
                self.amount(p)
            ),
            (p, t) if p == t => format!(
                "base power and base toughness each equal to {}",
                self.amount(p)
            ),
            (p, t) => format!(
                "base power {} and base toughness {}",
                self.amount(p),
                self.amount(t)
            ),
        }
    }
}
