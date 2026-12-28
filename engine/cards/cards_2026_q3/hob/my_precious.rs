// Generated from the card store by `just card header`: notes go below the end marker.
//! My Precious {3}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has hexproof and can't be blocked.
//! Equip—{2}, Pay 2 life.
//!
//! Allure of Power {1}{B}
//! Instant — Adventure
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Draw two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MyPrecious,
    PrintedShape::MyPrecious,
    &[
        Printed::MyPrecious.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
            }),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(Objects::AttachedTo),
                when: When::AsUsual,
            }),
            Ability::equip_for(Cost::of(mana("{2}"), &[CostPart::Life(2)])),
        ]),
        Printed::AllureOfPower
            .additional_cost(&[CostPart::sacrifice(creature())])
            .abilities(&[Ability::spell().effect(&draw(you(), 2))]),
    ],
);
