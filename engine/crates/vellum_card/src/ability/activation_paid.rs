//! What an activated ability reads of the mana that paid for it, and of several objects that did.

use super::Ability;
use crate::{AbilityKind, Amount, Chosen, Condition, CostAction, CostPart, Measure, Node, Subtype};

impl Ability {
    /// Whether it is an activated ability whose effect reads each of several permanents that its
    /// cost tapped ([`crate::Objects::Paid`]): "Tap two untapped creatures you control", and then
    /// "shares a creature type with each creature tapped this way".
    pub const fn reads_each_tapped(&self) -> bool {
        matches!(self.kind(), AbilityKind::Activated)
            && self.cost().taps_several()
            && self.names_paid()
    }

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

impl crate::Cost {
    /// Whether it has a part that taps a printed number of permanents, more than one, which its
    /// player chooses ([`CostPart::tap_n`]).
    const fn taps_several(&self) -> bool {
        let mut parts = self.parts();
        while let [part, rest @ ..] = parts {
            if let CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    measure: Measure::Count(2..),
                    ..
                },
            ) = part
            {
                return true;
            }
            parts = rest;
        }
        false
    }
}
