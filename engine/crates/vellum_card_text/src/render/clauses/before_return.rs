//! A condition on a creature that the instruction returns, asked before it leaves ([CR
//! 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c): "The controller of the spell or
//! ability follows its instructions in the order written").

use super::super::Ctx;
use crate::effect::{Condition, Effect, Objects};
use crate::filter::Filter;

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
