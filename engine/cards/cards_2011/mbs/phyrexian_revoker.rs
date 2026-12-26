// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Revoker {2}
//! Artifact Creature — Phyrexian Horror, 2/1
//!
//! As this creature enters, choose a nonland card name.
//! Activated abilities of sources with the chosen name can't be activated.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianRevoker
    .abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&nonland())),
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
