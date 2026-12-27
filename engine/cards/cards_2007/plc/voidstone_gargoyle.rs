// Generated from the card store by `just card header`: notes go below the end marker.
//! Voidstone Gargoyle {3}{W}{W}
//! Creature — Gargoyle, 3/3
//!
//! Flying
//! As this creature enters, choose a nonland card name.
//! Spells with the chosen name can't be cast.
//! Activated abilities of sources with the chosen name can't be activated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidstoneGargoyle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&nonland())),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastNamed(Named::Chosen),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Named(Named::Chosen),
                mana_abilities: true,
            },
            when: When::Never,
        }),
    ])
    .card();
