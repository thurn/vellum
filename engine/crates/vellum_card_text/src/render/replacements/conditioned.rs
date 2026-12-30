//! Where a replacement effect's clauses say its condition.

use super::super::Ctx;
use crate::ability::Ability;
use crate::continuous::{Replaced, Replacement, Rewrite};
use crate::effect::{Condition, Objects};
use crate::filter::Filter;

impl Ctx {
    /// Adds the condition of `ability`, a replacement effect, to its `clauses`, where it has one: "if
    /// you control a creature, ...", or "... unless it's your turn".
    pub(super) fn conditioned(&mut self, ability: &Ability, clauses: &mut [String]) {
        let &Replacement { replaces, rewrite } =
            ability.replacement().unwrap_or(&Replacement::NONE);
        if let Some(&condition) = ability.condition() {
            // "This land enters tapped unless it's your first, second, or third turn of the
            // game."
            if rewrite == Rewrite::EntersTapped
                && condition == crate::Condition::NOT_IN_YOUR_FIRST_THREE_TURNS
            {
                if let Some(first) = clauses.first_mut() {
                    first.push_str(" unless it's your first, second, or third turn of the game");
                }
                return;
            }
            // "This creature enters tapped unless it's your turn."
            if rewrite == Rewrite::EntersTapped
                && condition
                    == crate::Condition::Not(&crate::Condition::TurnOf(crate::Players::You))
            {
                if let Some(first) = clauses.first_mut() {
                    first.push_str(" unless it's your turn");
                }
                return;
            }
            // "As long as a permanent left the battlefield under your control this turn, if a source
            // you control would deal noncombat damage": revolt's condition stands before the "if".
            // "As long as you control a creature, if damage dealt to a planeswalker" does too.
            // "As long as this Equipment is attached to a creature, the first time you would create
            // one or more tokens each turn" does too, and "as long as this creature is attacking,
            // prevent all damage".
            // "As long as this creature is untapped, all damage that would be dealt to you".
            let while_untapped =
                condition == Condition::Is(Objects::This, Filter::Not(&Filter::Tapped));
            if matches!(replaces, Replaced::AllLoyaltyFromDamage(_))
                || matches!(
                    (replaces, rewrite),
                    (Replaced::Damage(_), Rewrite::DealtTo(_))
                ) && while_untapped
                || matches!(rewrite, Rewrite::MayCreateCopiesOf(_))
                || matches!(
                    (replaces, rewrite),
                    (Replaced::Damage(_), Rewrite::PreventAll)
                ) && matches!(condition, Condition::Is(Objects::This, Filter::Attacking))
                || matches!(replaces, Replaced::Damage(_))
                    && ability.designation() == crate::ability::Designation::Revolt
            {
                let condition = self.condition(condition);
                if let Some(first) = clauses.first_mut() {
                    *first = format!("as long as {condition}, {first}");
                }
                return;
            }
            // "As long as Archelos is tapped, other permanents enter tapped": the permanents are
            // told apart from the one whose status is read.
            if matches!(replaces, Replaced::Enters { .. })
                && matches!(rewrite, Rewrite::EntersTapped | Rewrite::EntersUntapped)
                && matches!(condition, Condition::Is(Objects::This, _))
            {
                let condition = self.condition(condition);
                if let Some(first) = clauses.first_mut() {
                    let other = if first.starts_with("permanents ") {
                        "other "
                    } else {
                        ""
                    };
                    *first = format!("as long as {condition}, {other}{first}");
                }
                return;
            }
            if let Some(first) = clauses.first_mut()
                && let Some(clause) = self.worded_after(replaces, rewrite, condition, first)
            {
                *first = clause;
                return;
            }
            let condition = self.condition(condition);
            if let Some(first) = clauses.first_mut() {
                *first = format!("if {condition}, {first}");
            }
        }
    }
}
