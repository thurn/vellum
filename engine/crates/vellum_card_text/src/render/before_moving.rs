//! A question about a target that an instruction moves: "Destroy target ... . If that
//! permanent was a Nissa planeswalker, draw a card."

use super::Ctx;
use crate::effect::{Condition, Effect, Objects};
use crate::filter::Filter;

impl Ctx {
    /// A definition asks what a target is before moving it, and moves it in both branches: one
    /// does more afterwards. Oracle text says the move once and then asks what the target was,
    /// which the game answers from its last known information ([CR 608.2h]). `None` for any
    /// other condition.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub(super) fn checked_before_moving(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Is(target @ Objects::Target(_), filter) = condition else {
            return None;
        };
        // "It was nonbasic" has no wording here: what a target wasn't keeps the two branches.
        if matches!(filter, Filter::Not(_)) {
            return None;
        }
        let moved = otherwise?;
        let Effect::Sequence([first, rest @ ..]) = *then else {
            return None;
        };
        // Both branches move the target, in the same way.
        let both = match (*first, *moved) {
            (
                Effect::Destroy {
                    objects: a,
                    regeneration: first,
                },
                Effect::Destroy {
                    objects: b,
                    regeneration: second,
                },
            ) => a == target && b == target && first == second,
            (Effect::Exile(a), Effect::Exile(b)) | (Effect::Counter(a), Effect::Counter(b)) => {
                a == target && b == target
            }
            _ => false,
        };
        if !both || rest.is_empty() {
            return None;
        }
        let mut clauses = self.effect(moved);
        self.asked_as_it_was = true;
        let asked = self.is_condition(target, filter);
        self.asked_as_it_was = false;
        let mut after = rest.iter().flat_map(|effect| self.effect(effect));
        let next = after.next()?;
        clauses.push(format!("if {asked}, {next}"));
        clauses.extend(after);
        Some(clauses)
    }
}
