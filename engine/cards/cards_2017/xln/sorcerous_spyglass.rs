// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorcerous Spyglass {2}
//! Artifact
//!
//! As this artifact enters, look at an opponent's hand, then choose any card name.
//! Activated abilities of sources with the chosen name can't be activated unless they're mana
//! abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SorcerousSpyglass
    .abilities(&[
        Ability::replacing(&Replacement::LOOK_AT_OPPONENTS_HAND),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName))
            .in_paragraph_before(),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Named(Named::Chosen),
                mana_abilities: false,
            },
            when: When::Never,
        }),
    ])
    .card();
