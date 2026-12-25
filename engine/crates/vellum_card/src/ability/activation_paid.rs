//! What an activated ability reads of the mana that paid for it.

use super::Ability;
use crate::{Amount, Condition, Node, Subtype};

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

    /// Whether it reads anything of the mana spent to activate it.
    pub fn reads_activation_mana(&self) -> bool {
        let mut asks = false;
        self.activation_sources(&mut |_| asks = true);
        asks || self.reads_activation_colors()
    }
}
