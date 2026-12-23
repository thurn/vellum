//! A fight whose two creatures are chosen in a sentence of their own, because what comes
//! between is done to one of them only if something was paid: "Choose target creature you
//! control and target creature you don't control. Put a +1/+1 counter on the creature you
//! control if the gift was promised. Then those creatures fight each other."

use super::Ctx;
use crate::effect::{Amount, Condition, Effect, Objects};
use crate::index::SpecIx;

impl Ctx {
    /// The clauses of such a fight ([CR 701.14a](https://yawgatog.com/resources/magic-rules/#R70114a):
    /// "A spell or ability may instruct a creature to fight another creature").
    pub(super) fn fight_named_before(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        // The gift is given before the other effects, and its keyword line says it (CR 702.174j).
        let effects = match effects {
            [gift, rest @ ..] if gift.promised_gift().is_some() => rest,
            other => other,
        };
        let [
            Effect::If {
                condition: condition @ Condition::Paid(_),
                then:
                    &Effect::AddCounters {
                        objects: Objects::Target(countered),
                        kind,
                        count: Amount::Fixed(1),
                    },
                otherwise: None,
            },
            Effect::Fight(Objects::Target(first), Objects::Target(second)),
        ] = *effects
        else {
            return None;
        };
        if countered != first || first != SpecIx::new(0) || self.mentioned.contains(&true) {
            return None;
        }
        let one = self.target(first)?;
        let other = self.target(second)?;
        let condition = self.condition(condition);
        Some(vec![
            format!("choose {one} and {other}"),
            format!(
                "put a {} counter on the creature you control if {condition}",
                kind.name()
            ),
            "then those creatures fight each other".to_owned(),
        ])
    }
}
