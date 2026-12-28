//! What an activated ability reads of what paid for it: the mana, and the permanent an Equipment
//! was unattached from.

use super::{Ability, Behavior};
use crate::{
    Amount, Condition, CostAction, CostPart, Effect, Filter, KeywordEffect, Node, Subtype,
};

impl Ability {
    /// Whether it reads how many colors of mana were spent to activate it
    /// ([`Amount::ActivationColorsSpent`]).
    pub fn reads_activation_colors(&self) -> bool {
        let mut reads = false;
        self.walk(&mut |node| {
            reads |= matches!(node, Node::Amount(Amount::ActivationColorsSpent));
        });
        reads
    }

    /// Calls `visit` with each subtype whose mana it asks was spent to activate it
    /// ([`Condition::ActivationSpentFrom`]).
    pub fn activation_sources(&self, visit: &mut dyn FnMut(Subtype)) {
        self.walk(&mut |node| {
            if let Node::Condition(Condition::ActivationSpentFrom(from)) = node {
                visit(*from);
            }
        });
    }

    /// Whether it notes the type of mana spent to activate it ([`KeywordEffect::NoteManaSpent`]).
    pub fn notes_activation_mana(&self) -> bool {
        if let Behavior::Data(effect) = self.body() {
            effect.any(&|instruction| {
                matches!(instruction, Effect::Keyword(KeywordEffect::NoteManaSpent))
            })
        } else {
            false
        }
    }

    /// Whether what it does depends on the kinds of mana spent to activate it, so that a payment
    /// offers each: it counts their colors or notes their types.
    pub fn reads_activation_kinds(&self) -> bool {
        self.reads_activation_colors() || self.notes_activation_mana()
    }

    /// Whether it reads anything of the mana spent to activate it.
    pub fn reads_activation_mana(&self) -> bool {
        let mut asks = false;
        self.activation_sources(&mut |_| asks = true);
        asks || self.reads_activation_kinds()
    }

    /// Whether its cost unattaches an Equipment: its source, or the one that granted it.
    pub fn cost_unattaches(&self) -> bool {
        self.cost().parts().iter().any(|part| {
            matches!(
                part,
                CostPart::This(CostAction::Unattach) | CostPart::Granter(CostAction::Unattach)
            )
        })
    }

    /// The filter of its [`Condition::UnattachedFrom`], if it asks one. An ability whose cost
    /// unattaches nothing is not walked.
    pub fn unattached_from(&self) -> Option<&'static Filter> {
        if !self.cost_unattaches() {
            return None;
        }
        let mut asked = None;
        self.walk(&mut |node| {
            if let Node::Condition(&Condition::UnattachedFrom(filter)) = node {
                asked = Some(filter);
            }
        });
        asked
    }
}
