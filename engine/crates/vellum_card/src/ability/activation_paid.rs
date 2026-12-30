//! What an activated ability reads of what paid for it: the mana, the permanent an Equipment was
//! unattached from, and several permanents that were tapped.

use super::{Ability, Behavior};
use crate::{
    AbilityKind, Amount, Chosen, Condition, CostAction, CostPart, Effect, Filter, KeywordEffect,
    Measure, Node, PaidAmount, Subtype, Zone,
};

impl Ability {
    /// Whether it is an activated ability whose effect reads each of several objects that its
    /// cost took ([`crate::Objects::Paid`]): "Tap two untapped creatures you control", and then
    /// "shares a creature type with each creature tapped this way", or Baron Helmut Zemo's
    /// "Copy those exiled cards", or Baba Lysaga's "card types among the sacrificed
    /// permanents". Never one whose X its cost settles ([`Ability::takes_x_from_cost`]): that X
    /// is read from the one object the cost takes, and a group of objects is kept where the X is.
    pub const fn reads_each_paid(&self) -> bool {
        matches!(self.kind(), AbilityKind::Activated)
            && !self.takes_x_from_cost()
            && (self.cost().taps_several()
                || self.cost().exiles_by_symbols()
                || self.cost().exiles_chosen()
                || self.cost().sacrifices_up_to())
            && self.names_paid()
    }

    /// Whether it is an activated ability whose effect reads the spell that its cost exiled from the
    /// stack, as "the exiled spell's mana value" does. Synthesis Pod.
    pub fn reads_exiled_spell(&self) -> bool {
        matches!(self.kind(), AbilityKind::Activated)
            && self.cost().parts().iter().any(|part| {
                matches!(part, CostPart::Chosen(CostAction::Exile, chosen)
                    if chosen.zone == Zone::Stack)
            })
            && self.names_paid()
    }

    /// Whether it is an activated ability whose effect grants permission to play or cast the card
    /// exiled to pay its cost ([`crate::Objects::Paid`] of [`CostAction::Exile`]), which must be
    /// recorded once it arrives in exile as a new object (see CR 400.7). Primordial Mist.
    pub fn permits_paid(&self) -> bool {
        if !matches!(self.kind(), AbilityKind::Activated) {
            return false;
        }
        if let Behavior::Data(effect) = self.body() {
            effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::PermitCast {
                        cards: crate::Objects::Paid(CostAction::Exile),
                        ..
                    } | Effect::PermitCastFreeFor {
                        cards: crate::Objects::Paid(CostAction::Exile),
                        ..
                    }
                )
            })
        } else {
            false
        }
    }

    /// Whether it reads which colors of mana were spent to activate it: how many
    /// ([`PaidAmount::ActivationColorsSpent`]), or whether a source shares one of them
    /// ([`Filter::SharesColorWithActivationMana`]).
    pub fn reads_activation_colors(&self) -> bool {
        let mut reads = false;
        self.walk(&mut |node| {
            reads |= matches!(
                node,
                Node::Amount(Amount::Paid(PaidAmount::ActivationColorsSpent))
                    | Node::Filter(Filter::SharesColorWithActivationMana)
            );
        });
        reads
    }

    /// Calls `visit` with each subtype whose mana it asks was spent to activate it
    /// ([`Condition::ActivationSpentFrom`]) or whose mana spent on it it counts
    /// ([`PaidAmount::ActivationManaFrom`]).
    pub fn activation_sources(&self, visit: &mut dyn FnMut(Subtype)) {
        self.walk(&mut |node| {
            if let Node::Condition(Condition::ActivationSpentFrom(from))
            | Node::Amount(Amount::Paid(PaidAmount::ActivationManaFrom(from))) = node
            {
                visit(*from);
            }
        });
    }

    /// Whether it counts the mana from a subtype spent to activate it
    /// ([`PaidAmount::ActivationManaFrom`]).
    pub fn counts_activation_mana(&self) -> bool {
        let mut counts = false;
        self.walk(&mut |node| {
            counts |= matches!(
                node,
                Node::Amount(Amount::Paid(PaidAmount::ActivationManaFrom(_)))
            );
        });
        counts
    }

    /// Whether no condition of it asks for the source of mana spent to activate it
    /// ([`Condition::ActivationSpentFrom`]).
    pub fn asks_no_activation_source(&self) -> bool {
        let mut none = true;
        self.walk(&mut |node| {
            none &= !matches!(node, Node::Condition(Condition::ActivationSpentFrom(_)));
        });
        none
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

    /// Whether it notes how much mana of each type was spent to activate it
    /// ([`KeywordEffect::NoteManaAmountSpent`]).
    pub fn notes_activation_amounts(&self) -> bool {
        if let Behavior::Data(effect) = self.body() {
            effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::Keyword(KeywordEffect::NoteManaAmountSpent)
                )
            })
        } else {
            false
        }
    }

    /// Whether what it does depends on the kinds of mana spent to activate it, so that a payment
    /// offers each: it counts their colors, or notes their types or how much of each there was.
    pub fn reads_activation_kinds(&self) -> bool {
        self.reads_activation_colors()
            || self.notes_activation_mana()
            || self.notes_activation_amounts()
    }

    /// Whether it reads anything of the mana spent to activate it that its stack entry keeps where it
    /// would keep X. The amounts it notes ([`Ability::notes_activation_amounts`]) are kept apart.
    pub fn reads_activation_mana(&self) -> bool {
        let mut asks = false;
        self.activation_sources(&mut |_| asks = true);
        asks || self.reads_activation_colors() || self.notes_activation_mana()
    }

    /// Whether its cost takes something chosen, whose number or total power the ability may keep in
    /// the place of its X.
    pub const fn counts_its_payment(&self) -> bool {
        let parts = self.cost().parts();
        let mut i = 0;
        while i < parts.len() {
            if !matches!(parts[i], CostPart::This(_)) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// Whether its cost unattaches an Equipment: its source, the one that granted it, or an
    /// attached permanent chosen from its source.
    pub fn cost_unattaches(&self) -> bool {
        self.cost().parts().iter().any(|part| {
            matches!(
                part,
                CostPart::This(CostAction::Unattach)
                    | CostPart::Granter(CostAction::Unattach)
                    | CostPart::UnattachFromSource(_)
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

impl crate::Cost {
    /// Whether a part of this cost exiles cards until their mana symbols reach a total
    /// ([`Measure::ManaSymbols`]).
    const fn exiles_by_symbols_part(part: &CostPart) -> bool {
        matches!(
            part,
            CostPart::Chosen(
                CostAction::Exile,
                Chosen {
                    measure: Measure::ManaSymbols(..),
                    ..
                },
            )
        )
    }

    /// Whether any part does ([`crate::Cost::exiles_by_symbols_part`]).
    pub const fn exiles_by_symbols(&self) -> bool {
        let mut parts = self.parts();
        while let [part, rest @ ..] = parts {
            if Self::exiles_by_symbols_part(part) {
                return true;
            }
            parts = rest;
        }
        false
    }

    /// Whether it has a part that exiles chosen cards ([`CostAction::Exile`]). A spell exiled from
    /// the stack is none of them: the effect reads what the one spell was there, as Synthesis Pod's
    /// "the exiled spell's mana value" does with its announced X, and not the card in exile.
    pub const fn exiles_chosen(&self) -> bool {
        let mut parts = self.parts();
        while let [part, rest @ ..] = parts {
            if let CostPart::Chosen(CostAction::Exile, chosen) = part
                && !matches!(chosen.zone, Zone::Stack)
            {
                return true;
            }
            parts = rest;
        }
        false
    }

    /// Whether it has a part that sacrifices up to a number of permanents, which its player
    /// chooses: "Sacrifice up to three permanents".
    pub const fn sacrifices_up_to(&self) -> bool {
        let mut parts = self.parts();
        while let [part, rest @ ..] = parts {
            if let CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    measure: Measure::UpTo(_),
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
