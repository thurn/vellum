//! "Creatures you don't control lose flying until end of turn if {G} was spent to cast this
//! spell": a condition on the mana spent, said after its instruction.

use super::Ctx;
use crate::effect::{Condition, Effect};

impl Ctx {
    /// The clauses of `then` with the condition after them, where the card's
    /// [`Wording`](crate::Wording) says it there.
    pub(super) fn spent_mana_said_last(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        if otherwise.is_none()
            && let Some(said) = super::shared_phrases::sacrificed_unless_spent(condition, then)
        {
            return Some(vec![said]);
        }
        let last = (self.wording).is_some_and(|wording| wording.puts_condition_last());
        if !last || otherwise.is_some() || !matches!(condition, Condition::SpentMana(_)) {
            return None;
        }
        let mut clauses = self.effect(then);
        let condition = self.condition(condition);
        let said = clauses.last_mut()?;
        if said.ends_with('.') {
            said.pop();
        }
        said.push_str(" if ");
        said.push_str(&condition);
        Some(clauses)
    }
}
