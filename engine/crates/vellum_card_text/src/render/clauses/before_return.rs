//! A condition on a creature that the instruction returns, asked before it leaves ([CR
//! 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c): "The controller of the spell or
//! ability follows its instructions in the order written").

use super::super::Ctx;
use crate::effect::{Condition, Effect, Objects};
use crate::filter::Filter;
use vellum_card::CounterEffect;

impl Ctx {
    /// "Return target creature to its owner's hand. If it was tapped, create a Map token.": the
    /// creature is asked about while it is still on the battlefield, so both branches return it.
    pub(in crate::render) fn tapped_before_return(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Is(target @ Objects::Target(_), Filter::Tapped) = condition else {
            return None;
        };
        let &Effect::Sequence([first @ Effect::ReturnToHand(moved), rest]) = then else {
            return None;
        };
        let Some(&Effect::ReturnToHand(also)) = otherwise else {
            return None;
        };
        if *moved != target || also != target {
            return None;
        }
        let mut clauses = self.effect(first);
        clauses.push(format!("if it was tapped, {}", self.effect(rest).join(" ")));
        Some(clauses)
    }
}

impl Ctx {
    /// The counter is removed before the test. A return from exile puts the card under
    /// its owner's control, which the text leaves implicit.
    pub(super) fn return_after_last_counter(&self, effects: &[Effect]) -> Option<Vec<String>> {
        use crate::{Amount, Comparison, ZoneSet};
        let [
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: Objects::This,
                kind: Some(kind),
                count: Amount::Fixed(n),
                up_to: false,
            }),
            Effect::If {
                condition:
                    Condition::Compare(
                        Amount::Counters(Objects::This, tested),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ),
                then: Effect::ReturnToBattlefield(Objects::This),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if kind != tested || self.ability?.zones() != ZoneSet::EXILE {
            return None;
        }
        let counters = super::super::arrival::render_counters(*kind, *n);
        Some(vec![
            format!("remove {counters} from it"),
            format!(
                "then if this card has no {} counters on it, return it to the battlefield",
                kind.name()
            ),
        ])
    }
}
