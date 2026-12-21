// Generated from the card store by `just card header`: notes go below the end marker.
//! Eidolon of Rhetoric {2}{W}
//! Enchantment Creature — Spirit, 1/4
//!
//! Each player can't cast more than one spell each turn.
// End of the generated card header.
// Phase draft 0512ff91f35d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EidolonOfRhetoric
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::SpellCap {
            spells: Filter::Any,
            limit: 1,
        },
        when: When::Never,
    })])
    .card();
