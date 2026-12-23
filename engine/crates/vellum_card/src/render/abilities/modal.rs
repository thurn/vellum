//! The paragraph of a modal ability, activated or triggered (CR 700.2).

use super::{Ability, AbilityKind, Ctx};
use crate::render::words::{capitalized, uncapitalized};

impl Ctx {
    /// A modal ability's paragraph: "Choose one —" and its modes, after the cost of an
    /// activated one ("{2}, Sacrifice this artifact: Choose one —").
    pub(super) fn modal_paragraph(&mut self, ability: &Ability, modal: &crate::Modal) -> String {
        if ability.kind() == AbilityKind::Activated {
            let cost = self.cost_text(ability.cost());
            format!("{cost}: {}", self.modal(modal, modal.modes.iter()))
        } else if let Some(trigger) = ability.trigger() {
            self.begin(&[], ability.trigger());
            let lead = self.trigger_text(trigger);
            let lead = self.trigger_condition(lead, ability);
            self.modal_after(&lead, ability, modal)
        } else {
            self.modal(modal, modal.modes.iter())
        }
    }

    /// A modal triggered ability's paragraph after its trigger condition, `lead`.
    pub(in crate::render) fn modal_after(
        &mut self,
        lead: &str,
        ability: &Ability,
        modal: &crate::Modal,
    ) -> String {
        // "Choose one that hasn't been chosen and you lose 2 life —": what the ability does
        // whichever mode is chosen is said before the dash.
        let first = self.body(ability.body());
        let modes = self.modal(modal, modal.modes.iter());
        let modes = match first.as_slice() {
            [] => modes,
            first => modes.replacen(" —", &format!(" and {} —", said_of_you(first)), 1),
        };
        format!("{}, {}", capitalized(lead), uncapitalized(&modes))
    }
}

/// Instructions to you as clauses with their subject, as they follow another instruction:
/// "you lose 2 life".
fn said_of_you(clauses: &[String]) -> String {
    let said: Vec<_> = clauses
        .iter()
        .map(|clause| {
            let clause = uncapitalized(clause);
            if clause.starts_with("you ") {
                clause
            } else {
                format!("you {clause}")
            }
        })
        .collect();
    said.join(" and ")
}
